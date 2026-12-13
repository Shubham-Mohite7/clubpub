//! iCal feeds (RFC 5545), serialized by hand (ADR 0016): CRLF line ends,
//! folding at 75 octets without splitting a UTF-8 character, TEXT escaping
//! of `\` `;` `,` and newlines. No VTIMEZONE: timed events are UTC, all-day
//! events use `VALUE=DATE` in the event's timezone (§5.9.4).
//!
//! Spec: §5.9.4, §5.9.1, §5.9.2

use crate::db::feeds::list_feed_events;
use crate::db::models::Actor;
use crate::domain::category::Category;
use crate::domain::dates::{parse_timezone, parse_utc, place_line};
use crate::error::{Error, Result};
use crate::federation::FedData;
use crate::feeds::{
    club_map, default_window, feed_response, filter_events_by_place, parse_feed_query,
    parse_query_pairs, FeedDefaults,
};
use axum::http::{HeaderMap, Uri};
use axum::response::Response;

/// Content type of the iCal feeds (RFC 5545).
///
/// Spec: §5.9.4
const ICAL_CONTENT_TYPE: &str = "text/calendar; charset=utf-8";

/// `Cache-Control` of the iCal feeds.
///
/// Spec: §5.9.4
const CACHE_CONTROL: &str = "public, max-age=300";

/// Escapes a TEXT value per RFC 5545 §3.3.11: `\` `;` `,` and newlines.
///
/// Spec: §5.9.4 (TEXT values escaped), RFC 5545
pub fn escape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {} // dropped
            _ => out.push(ch),
        }
    }
    out
}

/// Folds one content line at 75 octets (RFC 5545 §3.1) without splitting a
/// UTF-8 character: continuation lines are CRLF + one space (the space
/// counts towards the 75 octets, so continuation lines carry 74 octets of
/// content).
///
/// Spec: §5.9.4 (folding at 75 octets), RFC 5545 §3.1
pub fn fold_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut used = 0usize; // octets in the current output line
    let mut first = true;
    for ch in line.chars() {
        let ch_len = ch.len_utf8();
        let limit = if first { 75 } else { 74 }; // + 1 for the fold space
        if used + ch_len > limit {
            out.push_str("\r\n ");
            used = 1;
            first = false;
        }
        out.push(ch);
        used += ch_len;
    }
    out
}

/// Formats a stored RFC 3339 UTC timestamp as an iCal UTC date-time
/// (`YYYYMMDDTHHMMSSZ`, RFC 5545 §3.3.5).
///
/// Spec: §5.9.4 (UTC times for timed events)
fn ical_utc(value: &str) -> Result<String> {
    let dt =
        parse_utc(value).map_err(|err| Error::Internal(anyhow::anyhow!("event time: {err}")))?;
    Ok(dt.format("%Y%m%dT%H%M%SZ").to_string())
}

/// Formats a stored RFC 3339 UTC timestamp as a `VALUE=DATE` day in the
/// event's timezone (all-day events, §5.3 storage → §5.9.4 output).
///
/// Spec: §5.9.4 (VALUE=DATE in the event's timezone), §5.3
fn ical_date_local(value: &str, timezone: &str) -> Result<String> {
    let tz = parse_timezone(timezone)
        .map_err(|err| Error::Internal(anyhow::anyhow!("event timezone: {err}")))?;
    let dt =
        parse_utc(value).map_err(|err| Error::Internal(anyhow::anyhow!("event time: {err}")))?;
    Ok(dt.with_timezone(&tz).format("%Y%m%d").to_string())
}

/// The `STATUS` of a VEVENT: `CONFIRMED`, `CANCELLED`, `TENTATIVE` for
/// postponed (§5.9.4).
///
/// Spec: §5.9.4
fn ical_status(status: &str) -> &'static str {
    match status {
        "cancelled" => "CANCELLED",
        "postponed" => "TENTATIVE",
        _ => "CONFIRMED",
    }
}

/// Renders one VCALENDAR with the calendar properties of §5.9.4 and one
/// VEVENT per event (cancelled kept with `STATUS:CANCELLED`, deleted already
/// excluded by the query).
///
/// Spec: §5.9.4
fn render_ical(
    data: &FedData,
    club: Option<&Actor>,
    events: &[crate::db::models::Event],
    clubs: &std::collections::HashMap<i64, Actor>,
) -> Result<Vec<u8>> {
    let config = &data.config;
    let cal_name = match club {
        Some(c) => c.name.clone(),
        None => config.instance.name.clone(),
    };
    let cal_desc = match club {
        Some(c) => c.summary.clone(),
        None => config.instance.description.clone(),
    };
    let mut lines: Vec<String> = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        format!(
            "PRODID:-//ClubPub//{}//{}",
            config.domain,
            config.locale().tag().to_uppercase()
        ),
        "CALSCALE:GREGORIAN".to_owned(),
        "METHOD:PUBLISH".to_owned(),
        format!("X-WR-CALNAME:{}", escape_text(&cal_name)),
        format!("X-WR-CALDESC:{}", escape_text(&cal_desc)),
        format!("X-WR-TIMEZONE:{}", config.instance.timezone),
        "REFRESH-INTERVAL;VALUE=DURATION:PT1H".to_owned(),
        "X-PUBLISHED-TTL:PT1H".to_owned(),
    ];
    for event in events {
        let Some(event_club) = clubs.get(&event.actor_id) else {
            continue;
        };
        let stamp = event
            .updated
            .clone()
            .unwrap_or_else(|| event.published.clone());
        let stamp = ical_utc(&stamp)?;
        let category = Category::from_slug_or_default(
            event.category.as_deref().or(event_club.category.as_deref()),
        );
        let (dtstart, dtend) = if event.all_day {
            (
                format!(
                    "DTSTART;VALUE=DATE:{}",
                    ical_date_local(&event.start_time, &event.timezone)?
                ),
                match &event.end_time {
                    Some(end) => Some(format!(
                        "DTEND;VALUE=DATE:{}",
                        ical_date_local(end, &event.timezone)?
                    )),
                    None => None,
                },
            )
        } else {
            (
                format!("DTSTART:{}", ical_utc(&event.start_time)?),
                match &event.end_time {
                    Some(end) => Some(format!("DTEND:{}", ical_utc(end)?)),
                    None => None,
                },
            )
        };
        lines.push("BEGIN:VEVENT".to_owned());
        lines.push(format!("UID:{}@{}", event.uuid, config.domain));
        lines.push(format!("DTSTAMP:{stamp}"));
        lines.push(format!("LAST-MODIFIED:{stamp}"));
        lines.push(format!("SEQUENCE:{}", event.sequence));
        lines.push(format!("SUMMARY:{}", escape_text(&event.name)));
        // DESCRIPTION = plain text of content plus the web UI URL (§5.9.4).
        let description = format!("{}\n\n{}", event.content, config.web_event_url(&event.uuid));
        lines.push(format!("DESCRIPTION:{}", escape_text(&description)));
        lines.push(format!("URL:{}", config.web_event_url(&event.uuid)));
        // LOCATION = `location_name, street, postal_code locality` with the
        // club fallback (§5.9.4, §5.11.6).
        let location = place_line(event, event_club);
        if !location.is_empty() {
            lines.push(format!("LOCATION:{}", escape_text(&location)));
        }
        // GEO only for the event's own coordinates (§5.9.4).
        if let (Some(lat), Some(lon)) = (event.lat, event.lon) {
            lines.push(format!("GEO:{lat};{lon}"));
        }
        lines.push(format!("CATEGORIES:{}", category.label(config.locale())));
        lines.push(format!("STATUS:{}", ical_status(&event.status)));
        lines.push(dtstart);
        if let Some(dtend) = dtend {
            lines.push(dtend);
        }
        lines.push("END:VEVENT".to_owned());
    }
    lines.push("END:VCALENDAR".to_owned());
    let mut body = String::new();
    for line in lines {
        body.push_str(&fold_line(&line));
        body.push_str("\r\n");
    }
    Ok(body.into_bytes())
}

/// Shared iCal handler logic: parse the §5.9.1 parameters (default window
/// today − 30 days .. today + 365 days, §5.9.4; limit default 2000, max 5000),
/// select the events, render, and answer with ETag/304.
///
/// Spec: §5.9.4, §5.9.1
async fn ical_feed(
    headers: &HeaderMap,
    uri: &Uri,
    data: &FedData,
    club: Option<&Actor>,
) -> Result<Response> {
    let params = parse_query_pairs(uri.query());
    let (from, to) = default_window(&data.config, -30, 365).map_err(Error::BadRequest)?;
    let defaults = FeedDefaults {
        from: Some(from),
        to: Some(to),
        limit: 2000,
        max_limit: 5000,
    };
    let query = parse_feed_query(&params, &data.config, defaults).map_err(Error::BadRequest)?;
    let club_id = club.map(|c| c.id);
    let events = list_feed_events(
        &data.db,
        club_id,
        query.categories.as_deref(),
        query.from.as_deref(),
        query.to_end.as_deref(),
    )
    .await?;
    let club_ids: Vec<i64> = events.iter().map(|e| e.actor_id).collect();
    let clubs = club_map(&data.db, &club_ids).await?;
    let events = filter_events_by_place(events, &clubs, &query.place);
    let events: Vec<_> = events.into_iter().take(query.limit as usize).collect();
    let body = render_ical(data, club, &events, &clubs)?;
    let if_none_match = headers
        .get(axum::http::header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok());
    Ok(feed_response(
        body,
        ICAL_CONTENT_TYPE,
        CACHE_CONTROL,
        if_none_match,
        &[],
    ))
}

/// `GET /events.ics` – global iCal feed (RFC 5545).
///
/// Spec: §5.9.4, §5.2, §5.8 AC-08
pub async fn events_ical(headers: HeaderMap, uri: Uri, data: &FedData) -> Result<Response> {
    ical_feed(&headers, &uri, data, None).await
}

/// `GET /v/{slug}.ics` – iCal feed of a club (RFC 5545). Called only for
/// active clubs (the §5.2 status table is applied by `club_access`).
///
/// Spec: §5.9.4, §5.2, §5.8 AC-08
pub async fn club_ical(
    slug: &str,
    headers: HeaderMap,
    uri: Uri,
    data: &FedData,
) -> Result<Response> {
    let club = crate::db::actors::find_active_actor_by_slug(&data.db, slug)
        .await?
        .ok_or(Error::NotFound)?;
    ical_feed(&headers, &uri, data, Some(&club)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_escaping() {
        assert_eq!(escape_text("a\\b;c,d\ne"), "a\\\\b\\;c\\,d\\ne");
        assert_eq!(escape_text("Zeile\r\nUmbruch"), "Zeile\\nUmbruch");
    }

    #[test]
    fn folding_never_splits_utf8_and_stays_under_75_octets() {
        // 80 × 'ä' (2 octets each) = 160 octets.
        let line = format!("SUMMARY:{}", "ä".repeat(80));
        let folded = fold_line(&line);
        for part in folded.split("\r\n") {
            let content = part.strip_prefix(' ').unwrap_or(part);
            assert!(
                content.len() <= 75,
                "line too long: {} octets",
                content.len()
            );
            assert!(!content.is_empty());
        }
        // Unfolding (remove CRLF + space) restores the original line.
        assert_eq!(folded.replace("\r\n ", ""), line);
        // A long ASCII line folds at 75/74 octets.
        let line = format!("DESCRIPTION:{}", "x".repeat(200));
        let folded = fold_line(&line);
        assert_eq!(folded.replace("\r\n ", ""), line);
        let mut parts = folded.split("\r\n");
        assert_eq!(parts.next().unwrap().len(), 75);
        assert!(parts.next().unwrap().starts_with(' '));
    }

    #[test]
    fn status_mapping() {
        assert_eq!(ical_status("scheduled"), "CONFIRMED");
        assert_eq!(ical_status("cancelled"), "CANCELLED");
        assert_eq!(ical_status("postponed"), "TENTATIVE");
    }
}
