//! RSS feeds (RSS 2.0), serialized by hand (ADR 0016): XML escaping, items
//! newest `published` first, events and notes mixed.
//!
//! Spec: §5.9.5, §5.9.1, §5.9.2

use crate::db::feeds::{list_feed_events, list_feed_notes};
use crate::db::models::Actor;
use crate::domain::category::Category;
use crate::domain::dates::{parse_timezone, parse_utc};
use crate::error::{Error, Result};
use crate::federation::FedData;
use crate::feeds::{
    club_map, feed_response, filter_events_by_place, filter_notes_by_club, parse_feed_query,
    parse_query_pairs, FeedDefaults,
};
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use chrono::Utc;

/// Content type of the RSS feeds.
///
/// Spec: §5.9.5
const RSS_CONTENT_TYPE: &str = "application/rss+xml; charset=utf-8";

/// `Cache-Control` of the RSS feeds.
///
/// Spec: §5.9.5
const CACHE_CONTROL: &str = "public, max-age=300";

/// Escapes an XML text/attribute value (`&` `<` `>` `"` `'`).
///
/// Spec: §5.9.5 (XML escaping)
pub fn escape_xml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Formats a stored RFC 3339 UTC timestamp as an RFC 822 date-time
/// (`pubDate`/`lastBuildDate`, RSS 2.0 / RFC 822; English weekday/month
/// names as chrono formats them).
///
/// Spec: §5.9.5
pub fn rfc822(value: &str) -> Result<String> {
    let dt =
        parse_utc(value).map_err(|err| Error::Internal(anyhow::anyhow!("timestamp: {err}")))?;
    Ok(dt.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
}

/// RFC 822 for the current time (`lastBuildDate`, `Last-Modified` header).
///
/// Spec: §5.9.5
fn rfc822_now() -> String {
    Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}

/// The event item title: the date in the event's timezone and instance
/// locale, then ` – ` and the name (§5.9.5: de `12.06.2027 – Sommerfest`,
/// en `12 Jun 2027 – Summer fair`).
///
/// Spec: §5.9.5, §5.14
fn event_title(event: &crate::db::models::Event, locale: crate::locale::Locale) -> Result<String> {
    use chrono::Datelike;
    let tz = parse_timezone(&event.timezone)
        .map_err(|err| Error::Internal(anyhow::anyhow!("event timezone: {err}")))?;
    let start = parse_utc(&event.start_time)
        .map_err(|err| Error::Internal(anyhow::anyhow!("event start: {err}")))?
        .with_timezone(&tz);
    let date = locale.rss_title_date(start.day(), start.month(), start.year());
    Ok(format!("{date} – {}", event.name))
}

/// The note item title: the first 80 characters of the content (§5.9.5).
///
/// Spec: §5.9.5
fn note_title(content: &str) -> String {
    let mut out: String = content.chars().take(80).collect();
    if content.chars().count() > 80 {
        out.push('…');
    }
    out
}

/// One RSS item (event or note). `published` (RFC 3339) is kept for the
/// newest-first ordering; `pub_date` is its RFC 822 rendering (§5.9.5).
struct RssItem {
    title: String,
    link: String,
    guid: String,
    published: String,
    description: String,
    category_label: String,
}

/// Renders the RSS 2.0 document (§5.9.5).
///
/// Spec: §5.9.5
fn render_rss(
    channel_title: &str,
    channel_link: &str,
    channel_desc: &str,
    self_url: &str,
    language: &str,
    items: &[RssItem],
) -> Result<String> {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n");
    out.push_str(&format!("<title>{}</title>\n", escape_xml(channel_title)));
    out.push_str(&format!("<link>{}</link>\n", escape_xml(channel_link)));
    out.push_str(&format!(
        "<description>{}</description>\n",
        escape_xml(channel_desc)
    ));
    out.push_str(&format!("<language>{language}</language>\n"));
    out.push_str(&format!(
        "<lastBuildDate>{}</lastBuildDate>\n",
        rfc822_now()
    ));
    out.push_str(&format!(
        "<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        escape_xml(self_url)
    ));
    out.push_str("<ttl>60</ttl>\n");
    for item in items {
        out.push_str("<item>\n");
        out.push_str(&format!("<title>{}</title>\n", escape_xml(&item.title)));
        out.push_str(&format!("<link>{}</link>\n", escape_xml(&item.link)));
        out.push_str(&format!(
            "<guid isPermaLink=\"false\">{}</guid>\n",
            escape_xml(&item.guid)
        ));
        out.push_str(&format!(
            "<pubDate>{}</pubDate>\n",
            rfc822(&item.published)?
        ));
        out.push_str(&format!(
            "<description>{}</description>\n",
            escape_xml(&item.description)
        ));
        out.push_str(&format!(
            "<category>{}</category>\n",
            escape_xml(&item.category_label)
        ));
        out.push_str("</item>\n");
    }
    out.push_str("</channel>\n</rss>\n");
    Ok(out)
}

/// Shared RSS handler logic: parse the §5.9.1 parameters (no default date
/// window; `from`/`to` only when given and then applied to events, §5.9.5;
/// `limit` default 50, max 100), select events and notes, merge newest
/// `published` first, render, answer with ETag/304/`Last-Modified`.
///
/// Spec: §5.9.5, §5.9.1
async fn rss_feed(
    headers: &HeaderMap,
    uri: &Uri,
    data: &FedData,
    club: Option<&Actor>,
) -> Result<Response> {
    let params = parse_query_pairs(uri.query());
    let defaults = FeedDefaults {
        from: None,
        to: None,
        limit: 50,
        max_limit: 100,
    };
    let query = parse_feed_query(&params, &data.config, defaults).map_err(Error::BadRequest)?;
    let club_id = club.map(|c| c.id);

    // Events: window only when from/to were given explicitly (query.from is
    // None otherwise, §5.9.5); cancelled and deleted omitted.
    let events = list_feed_events(
        &data.db,
        club_id,
        query.categories.as_deref(),
        query.from.as_deref(),
        query.to_end.as_deref(),
    )
    .await?;
    // Notes first (their clubs are needed in the map even when the event
    // window excludes all events): no date window; filtered by the club's
    // category/place (§5.9.5).
    let notes = list_feed_notes(&data.db, club_id).await?;
    let mut club_ids: Vec<i64> = events.iter().map(|e| e.actor_id).collect();
    club_ids.extend(notes.iter().map(|n| n.actor_id));
    let mut clubs = club_map(&data.db, &club_ids).await?;
    if let Some(c) = club {
        clubs.insert(c.id, c.clone());
    }
    let events = filter_events_by_place(events, &clubs, &query.place)
        .into_iter()
        .filter(|e| e.status != "cancelled")
        .collect::<Vec<_>>();
    let notes = filter_notes_by_club(notes, &clubs, &query);

    // Merge newest published first, apply the item limit (§5.9.5).
    let mut items: Vec<RssItem> = Vec::new();
    for event in &events {
        let Some(event_club) = clubs.get(&event.actor_id) else {
            continue;
        };
        let category = Category::from_slug_or_default(
            event.category.as_deref().or(event_club.category.as_deref()),
        );
        items.push(RssItem {
            title: event_title(event, data.config.locale())?,
            link: data.config.web_event_url(&event.uuid),
            guid: format!("{}/e/{}", data.config.base_url(), event.uuid),
            published: event.published.clone(),
            description: event.content.clone(),
            category_label: category.label(data.config.locale()).to_owned(),
        });
    }
    for note in &notes {
        let Some(note_club) = clubs.get(&note.actor_id) else {
            continue;
        };
        let category = Category::from_slug_or_default(note_club.category.as_deref());
        items.push(RssItem {
            title: note_title(&note.content),
            link: data.config.web_note_url(&note.uuid),
            guid: format!("{}/n/{}", data.config.base_url(), note.uuid),
            published: note.published.clone(),
            description: note.content.clone(),
            category_label: category.label(data.config.locale()).to_owned(),
        });
    }
    items.sort_by(|a, b| b.published.cmp(&a.published)); // RFC 3339 sorts chronologically
    items.truncate(query.limit as usize);

    let (channel_title, channel_link, channel_desc) = match club {
        Some(c) => (
            c.name.clone(),
            data.config.web_club_url(&c.slug),
            c.summary.clone(),
        ),
        None => (
            data.config.instance.name.clone(),
            format!("{}/", data.config.web_base_url()),
            data.config.instance.description.clone(),
        ),
    };
    let self_url = match uri.query() {
        Some(q) => format!("{}{}?{}", data.config.base_url(), uri.path(), q),
        None => format!("{}{}", data.config.base_url(), uri.path()),
    };
    let body = render_rss(
        &channel_title,
        &channel_link,
        &channel_desc,
        &self_url,
        data.config.locale().tag(),
        &items,
    )?;
    let if_none_match = headers
        .get(axum::http::header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok());
    let last_modified = rfc822_now();
    Ok(feed_response(
        body.into_bytes(),
        RSS_CONTENT_TYPE,
        CACHE_CONTROL,
        if_none_match,
        &[("last-modified", last_modified)],
    ))
}

/// `GET /events.rss` – global RSS feed.
///
/// Spec: §5.9.5, §5.2
pub async fn events_rss(headers: HeaderMap, uri: Uri, data: &FedData) -> Result<Response> {
    rss_feed(&headers, &uri, data, None).await
}

/// `GET /v/{slug}.rss` – RSS feed of a club. Called only for active clubs
/// (the §5.2 status table is applied by `club_access`).
///
/// Spec: §5.9.5, §5.2
pub async fn club_rss(
    slug: &str,
    headers: HeaderMap,
    uri: Uri,
    data: &FedData,
) -> Result<Response> {
    let club = crate::db::actors::find_active_actor_by_slug(&data.db, slug)
        .await?
        .ok_or(Error::NotFound)?;
    rss_feed(&headers, &uri, data, Some(&club)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_escaping() {
        assert_eq!(
            escape_xml("a & b <c> \"d\" 'e'"),
            "a &amp; b &lt;c&gt; &quot;d&quot; &apos;e&apos;"
        );
    }

    #[test]
    fn rfc822_format() {
        assert_eq!(
            rfc822("2027-06-12T12:00:00Z").unwrap(),
            "Sat, 12 Jun 2027 12:00:00 GMT"
        );
    }

    #[test]
    fn note_title_truncates_at_80_chars() {
        let long = "x".repeat(100);
        let title = note_title(&long);
        assert_eq!(title.chars().count(), 81); // 80 + ellipsis
        assert!(title.ends_with('…'));
        assert_eq!(note_title("kurz"), "kurz");
    }
}
