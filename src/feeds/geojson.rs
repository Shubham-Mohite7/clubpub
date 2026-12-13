//! `GET /karte.geojson` – map data as GeoJSON (RFC 7946), serialized with
//! `serde_json` (ADR 0016).
//!
//! Spec: §5.9.3, §5.9.1, §5.9.2

use crate::db::feeds::{count_upcoming_events_by_club, list_feed_events, list_map_clubs};
use crate::domain::category::Category;
use crate::domain::dates::effective_coordinates;
use crate::error::{Error, Result};
use crate::federation::FedData;
use crate::feeds::{
    club_map, default_window, feed_response, filter_clubs, filter_events_by_place, now_rfc3339,
    parse_feed_query, parse_query_pairs, FeedDefaults,
};
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use std::collections::HashMap;

/// Content type of the map data (RFC 7946).
///
/// Spec: §5.9.3
const GEOJSON_CONTENT_TYPE: &str = "application/geo+json; charset=utf-8";

/// `Cache-Control` of the map data.
///
/// Spec: §5.9.3
const CACHE_CONTROL: &str = "public, max-age=60";

/// Rounds a coordinate to 5 decimals (RFC 7946 §4, §5.9.3).
///
/// Spec: §5.9.3
fn round5(value: f64) -> f64 {
    (value * 1e5).round() / 1e5
}

/// `GET /karte.geojson` – `FeatureCollection` of `Point` features: events
/// (club active, not deleted, not cancelled, within the window; postponed
/// included) and active clubs with coordinates. Events without own or club
/// coordinates and clubs without coordinates are omitted; dates never
/// remove clubs (§5.9.1). Events by `start_time`, `uuid`; clubs by `slug`;
/// `limit` (default 500, max 1000) applies to events only. Query
/// parameters per §5.9.1 (`category`, `place`, `from`, `to`, `limit`),
/// errors `400` plain text. `Cache-Control: public, max-age=60`, strong
/// `ETag`, `304` on `If-None-Match`.
///
/// Spec: §5.9.3, §5.9.1, §5.9.2, §5.8 AC-07
pub async fn map_geojson(headers: HeaderMap, uri: Uri, data: FedData) -> Result<Response> {
    let params = parse_query_pairs(uri.query());
    let (from, to) = default_window(&data.config, 0, 90).map_err(Error::BadRequest)?;
    let defaults = FeedDefaults {
        from: Some(from),
        to: Some(to),
        limit: 500,
        max_limit: 1000,
    };
    let query = parse_feed_query(&params, &data.config, defaults).map_err(Error::BadRequest)?;

    // Clubs: active with coordinates; dates never remove clubs (§5.9.1).
    let clubs = list_map_clubs(&data.db).await?;
    let clubs = filter_clubs(clubs, &query);
    let upcoming = count_upcoming_events_by_club(&data.db, &now_rfc3339()).await?;
    let upcoming: HashMap<i64, i64> = upcoming.into_iter().collect();

    // Events: window test in SQL, place filter with club fallback in Rust.
    let events = list_feed_events(
        &data.db,
        None,
        query.categories.as_deref(),
        query.from.as_deref(),
        query.to_end.as_deref(),
    )
    .await?;
    let club_ids: Vec<i64> = events.iter().map(|e| e.actor_id).collect();
    let club_rows = club_map(&data.db, &club_ids).await?;
    let events = filter_events_by_place(events, &club_rows, &query.place);

    let mut features = Vec::new();
    for event in events.iter().take(query.limit as usize) {
        if event.status == "cancelled" {
            continue; // §5.9.3: cancelled events are excluded
        }
        let Some(club) = club_rows.get(&event.actor_id) else {
            continue;
        };
        let (lat, lon) = effective_coordinates(event, club);
        let (Some(lat), Some(lon)) = (lat, lon) else {
            continue; // §5.9.3: without own or club coordinates the event is omitted
        };
        let coordinates_source = if event.lat.is_some() && event.lon.is_some() {
            "event"
        } else {
            "club"
        };
        let (locality, _postal) = crate::feeds::effective_place(event, club);
        features.push(serde_json::json!({
            "type": "Feature",
            "id": format!("event:{}", event.uuid),
            "geometry": {
                "type": "Point",
                "coordinates": [round5(lon), round5(lat)],
            },
            "properties": {
                "type": "event",
                "uuid": event.uuid,
                "name": event.name,
                "url": data.config.web_event_url(&event.uuid),
                "club_slug": club.slug,
                "club_name": club.name,
                "category": crate::feeds::effective_category_slug(event, club),
                "start": event.start_time,
                "end": event.end_time,
                "all_day": event.all_day,
                "timezone": event.timezone,
                "status": event.status,
                "location_name": event.location_name,
                "locality": locality,
                "coordinates_source": coordinates_source,
            }
        }));
    }
    for club in &clubs {
        let (Some(lat), Some(lon)) = (club.lat, club.lon) else {
            continue;
        };
        features.push(serde_json::json!({
            "type": "Feature",
            "id": format!("club:{}", club.slug),
            "geometry": {
                "type": "Point",
                "coordinates": [round5(lon), round5(lat)],
            },
            "properties": {
                "type": "club",
                "slug": club.slug,
                "name": club.name,
                "url": data.config.web_club_url(&club.slug),
                "category": Category::from_slug_or_default(club.category.as_deref()).slug(),
                "locality": club.locality,
                "upcoming_event_count": upcoming.get(&club.id).copied().unwrap_or(0),
            }
        }));
    }

    let body = serde_json::to_vec(&serde_json::json!({
        "type": "FeatureCollection",
        "features": features,
    }))
    .map_err(|err| Error::Internal(anyhow::anyhow!("serialize geojson: {err}")))?;
    let if_none_match = headers
        .get(axum::http::header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok());
    Ok(feed_response(
        body,
        GEOJSON_CONTENT_TYPE,
        CACHE_CONTROL,
        if_none_match,
        &[],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_5_decimals() {
        assert_eq!(round5(7.0000049), 7.0);
        assert_eq!(round5(49.234567), 49.23457);
        assert_eq!(round5(-0.000004), -0.0);
    }
}
