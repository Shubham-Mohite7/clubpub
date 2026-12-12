# ClubPub – Vereine im Fediverse: Tech-Stack und MVP-Spezifikation

Stand: 2026-12-12 · Autor: Andreas

> Dieses Dokument ist die **einzige Quelle der Wahrheit** für ClubPub.
> Code, Tests und ADRs verweisen auf seine Abschnitte (`§5.5` usw.).
> Übernommen aus dem Claude-Docs-Dokument „Vereine im Fediverse: Tech-Stack
> und MVP-Spezifikation“; Änderungen werden ab jetzt nur noch hier gemacht
> und in §0.2 protokolliert.

## 0. Über dieses Dokument

### 0.1 Kennzeichnung

- **[Spec]** = W3C ActivityPub / Activity Streams 2.0 (normativ).
- **[Konv]** = Mastodon- oder Mobilizon-Konvention (nicht Teil der W3C-Spezifikation,
  aber für Interoperabilität nötig).

### 0.2 Änderungsprotokoll

| Datum      | Abschnitt | Änderung |
|------------|-----------|----------|
| 2026-12-12 | alle      | Übernahme aus dem Claude-Docs-Dokument, Abschnitte nummeriert, Akzeptanzkriterien mit IDs (AK-01 …). |
| 2026-12-12 | §0.3      | Offene Fragen ergänzt (Q-01 bis Q-04). |
| 2026-12-12 | §2.2      | axum 0.7 (von `activitypub_federation` 0.6.6 vorgegeben); Kachel-Datei wird nicht eingebettet. |
| 2026-12-12 | §5.2      | `GET /healthz`, `/static/…`, `/tiles/saarland.pmtiles` ergänzt; Content Negotiation nach AP §3.2 präzisiert. |
| 2026-12-12 | §5.3      | Tabellen- und Spaltennamen auf Englisch; Tabellen `instance` und `received_activity` neu; `actor` umfasst Verein und Relay; `delivery_job` mit signierendem Actor und letztem Fehler. |
| 2026-12-12 | §5.5      | HTTP Signatures und Digest als [Konv] gekennzeichnet. |
| 2026-12-12 | §5.7      | Konfigurationsfelder präzisiert, `debug` für die Entwicklung. |

### 0.3 Offene Fragen

- **Q-01 Zusagen im MVP?** Die Projektbeschreibung nennt „Mastodon- und
  Mobilizon-Nutzer können Vereinen folgen und Events zusagen“. Laut §4 sind
  Zusagen (`Join`, Platzlimit, Warteliste) erst Phase 2; im MVP gilt
  `joinMode: external` (§5.4). Bis zur Entscheidung gilt §4.
- **Q-02 Markenrecherche** „ClubPub“ bei DPMA und EUIPO steht aus (§1).
- **Q-03 Zurückstellen von Servern** mit dauerhaften Fehlern (§5.6): Schwellwert
  und Dauer sind noch festzulegen.
- **Q-04 Filterparameter** für Karte und Liste (§4 F-04, §5.2 `/karte.geojson`):
  Namen und Format der Parameter für Kategorie, Ort und Datum sind festzulegen,
  bevor AK-07 vollständig getestet werden kann.

## 1. Kurzfazit

Entschieden ist **Rust**: eine einzelne Binary auf Basis von axum und
`activitypub_federation` (Lemmy), mit SQLite, serverseitig gerenderten Templates
und MapLibre für die Karte. Der Protokollteil (Signaturen, WebFinger, Inbox) ist
damit fertig, und der Compiler fängt viele Fehler beim Verarbeiten fremder
Fediverse-Daten ab.

Performance war nicht der entscheidende Grund. Bei einigen tausend Vereinen ist
die Last klein. Go wäre ebenso tragfähig gewesen; Rust passt besser zur
vorhandenen Erfahrung und bringt die vollständigere ActivityPub-Bibliothek mit.

**Name:** Die Software heißt **ClubPub** („Pub“ für ActivityPub und die
Vereinskneipe). Eine Markenrecherche bei DPMA und EUIPO steht noch aus.

## 2. Stack

### 2.1 Stack-Vergleich

| Kriterium | Go | Rust | Elixir | TypeScript |
|---|---|---|---|---|
| ActivityPub-Bibliothek | superseriousbusiness/activity (go-fed-Fork, von GoToSocial gepflegt, letzter Commit Jan. 2026); GoActivityPub (NLnet-gefördert seit Okt. 2025) | `activitypub_federation` 0.6.6 von Lemmy: Signaturen, WebFinger, Inbox, Zustell-Queue mit Retries, für axum und actix | Keine eigenständige; Code steckt in Mobilizon und Akkoma | Fedify: das vollständigste Framework |
| HTTP Signatures | superseriousbusiness/httpsig (draft-cavage) | In der Bibliothek enthalten | Im jeweiligen Projekt | In Fedify enthalten |
| Referenzprojekt | GoToSocial (SQLite oder Postgres, 250–350 MiB RAM) | Lemmy | Mobilizon, Akkoma | Hollo, Ghost |
| Auslieferung | Eine statische Binary, auch ohne C-Compiler mit reinem Go-SQLite | Eine Binary, lange Kompilierzeiten | Erlang-Release, Laufzeitumgebung nötig | Node, Deno oder Bun plus Abhängigkeiten |
| Einstieg und Beiträge Dritter | Leicht zu lernen, viele Entwickler | Steile Lernkurve | Kleine Community | Sehr leicht |
| Passt zu den Vorgaben | Ja | Ja, aber aufwändiger | Teilweise | Nein (Node ausgeschlossen) |

**Entscheidung:** Rust (12.12.2026), weil Erfahrung vorhanden ist und
`activitypub_federation` den Protokollteil fertig mitbringt. Go bleibt im
Vergleich als Begründung stehen.

### 2.2 Rust-Stack

- **Web:** axum 0.7 mit `activitypub_federation` 0.6.x für Signaturen, WebFinger und
  Inbox-Verarbeitung. Die Bibliothek bindet axum 0.7 ein; ein Wechsel auf axum 0.8
  erst mit einer stabilen Bibliotheksversion, die es unterstützt. Lizenz der
  Bibliothek: AGPL-3.0, geprüft in ADR 0003.
- **Objekte:** Eigene serde-Structs für Group, Event (FEP-8a8e plus
  Mobilizon-Felder) und Note; beim Empfang tolerant parsen (`#[serde(default)]`,
  unbekannte Felder ignorieren).
- **Zustellung:** Die Queue der Bibliothek hält Aufträge im Speicher. Für den MVP
  stattdessen eine eigene Tabelle `delivery_job` (§5.3) in SQLite und Versand per
  `SendActivityTask`, damit nach einem Neustart nichts verloren geht.
- **Datenbank:** SQLite im WAL-Modus über sqlx (zur Kompilierzeit geprüfte
  Abfragen), Postgres später optional.
- **Frontend:** serverseitige Templates (z. B. askama), wenig JavaScript, kein SPA-Build.
- **Karte:** MapLibre GL JS mit einer selbst gehosteten PMTiles-Datei nur für das
  Saarland, kein Tile-Server nötig.
- **Auslieferung:** eine statische Binary (musl), Templates und statische Dateien
  (CSS, JS, MapLibre) eingebettet. Ausgenommen ist die Kachel-Datei
  (`saarland.pmtiles`, mehrere hundert MB): Sie liegt im Datenverzeichnis, wird mit
  HTTP-Range-Anfragen ausgeliefert und separat gesichert (§5.7).

## 3. Performance

Die Last entsteht nicht durch Seitenaufrufe, sondern durch die Verteilung an
andere Server und durch Signaturen. Beides ist bei dieser Größe gut beherrschbar.

- **Verteilung:** Ein Termin eines Vereins mit 500 Followern auf 100 Servern
  bedeutet dank `sharedInbox` rund 100 signierte POST-Anfragen, nicht 500. Bei
  einigen tausend Vereinen und wenigen Terminen pro Woche sind das wenige
  Anfragen pro Minute.
- **Signaturen:** Pro ausgehender Anfrage eine RSA-Signatur, pro eingehender eine
  Prüfung plus ein gecachter Abruf des fremden Schlüssels. Das sind Millisekunden.
- **Echte Engpässe:** langsame oder tote fremde Server. Deshalb Zustellung
  asynchron mit Timeouts, exponentiellem Backoff und Aufgeben nach einigen Tagen.
- **SQLite:** Ein einzelner Schreiber reicht, solange Schreibzugriffe kurz sind.
  WAL-Modus erlaubt parallele Lesezugriffe.

Die Zahlen sind Abschätzungen, keine Messungen. Ein Lasttest gehört in den Pilot.

## 4. MVP und spätere Features

| Feature | MVP | Phase 2 | Phase 3 |
|---|---|---|---|
| F-01 Verein als Group-Actor, folgbar aus Mastodon und Mobilizon | Ja | | |
| F-02 Termine (Event nach FEP-8a8e, Mobilizon-kompatibel) | Ja | | |
| F-03 Mitteilungen (Note) | Ja | | |
| F-04 Karte und Liste mit Filter (Kategorie, Ort, Datum) | Ja | | |
| F-05 iCal- und RSS-Feed je Verein und global | Ja | | |
| F-06 Posteingang für Erwähnungen und Antworten | Ja | | |
| F-07 Vereinsregistrierung mit Selbsterklärung, Freischaltung durch Admin | Ja | | |
| F-08 Moderation: Melden, Sperren, Server blockieren | Ja | | |
| F-09 Relay-Actor für Mobilizon-Instanzen | Ja | | |
| Zusagen per Join, Platzlimit, Warteliste (TentativeAccept) | | Ja | |
| Zusage aus Mastodon per Umfrage, Webformular ohne Account | | Ja | |
| Postcode-Verifizierung, Haken auf der Karte | | Ja | |
| Fremde Vereine (Mobilizon-Gruppen) auf der Karte | | Ja | |
| Erinnerungen per E-Mail | | Ja | |
| Mehrere Vorstände pro Verein mit Rollen | | Ja | |
| Eigene Domain pro Verein | | | Ja |
| Kontoumzug (Move), Export | | | Ja |
| Postgres als Option, mehrere Regionen | | | Ja |
| RFC-9421-Signaturen | | | Ja, sobald Mastodon sie ausgehend nutzt |

## 5. MVP-Spezifikation

Der MVP ist ein einzelner Server für eine Region. Vereine veröffentlichen Termine
und Mitteilungen, die auf einer Karte erscheinen und ins Fediverse föderiert
werden.

### 5.1 Rollen

- **Instanz-Admin:** schaltet Vereine frei, moderiert, blockiert Server.
- **Vereinskonto:** ein Login pro Verein (E-Mail plus Passwort, Argon2id).
  Personen sind keine Actors.
- **Besucher:** sieht Karte, Vereine und Termine ohne Konto.
- **Fediverse-Nutzer:** folgt, erwähnt, antwortet von Mastodon, Mobilizon usw. aus.

### 5.2 URL-Schema

| Pfad | Zweck |
|---|---|
| `GET /healthz` | Betriebsprüfung für Reverse Proxy und Container: `200 OK`, Text `ok`, prüft die Datenbankverbindung |
| `GET /.well-known/webfinger` | `acct:slug@domain` auflösen, RFC 7033 [Konv] |
| `GET /.well-known/nodeinfo`, `/nodeinfo/2.1` | Software-Info [Konv] |
| `GET /v/{slug}` | Verein: HTML oder AS2-JSON per Content Negotiation (siehe unten) |
| `POST /v/{slug}/inbox` | Inbox des Vereins [Spec] |
| `GET /v/{slug}/outbox` | Outbox als `OrderedCollection`, seitenweise [Spec] |
| `GET /v/{slug}/followers`, `/following` | Nur `totalItems`, keine Liste (Datenschutz) |
| `POST /inbox` | Shared Inbox [Spec 7.1.3] |
| `GET /relay`, `POST /relay/inbox` | Relay-Actor für Mobilizon-Instanzen [Konv] |
| `GET /e/{uuid}`, `GET /n/{uuid}` | Termin bzw. Mitteilung, HTML oder AS2 |
| `GET /v/{slug}.ics`, `/v/{slug}.rss`, `/termine.ics` | Feeds |
| `GET /karte.geojson` | Vereine und kommende Termine für die Karte |
| `GET /` | Startseite mit Karte und Liste |
| `GET /static/{pfad}` | Eingebettete statische Dateien (CSS, JS, MapLibre GL JS, pmtiles.js) |
| `GET /tiles/saarland.pmtiles` | Kachel-Datei aus dem Datenverzeichnis, mit HTTP-Range-Unterstützung |

**Content Negotiation [Spec 3.2]:** Enthält der `Accept`-Header
`application/ld+json; profile="https://www.w3.org/ns/activitystreams"` oder
`application/activity+json`, wird das AS2-Objekt mit
`Content-Type: application/activity+json` ausgeliefert, sonst HTML. Das gilt für
`/v/{slug}`, `/e/{uuid}`, `/n/{uuid}` und `/relay`.

### 5.3 Datenmodell (SQLite)

Tabellen- und Spaltennamen sind englisch. Zeitpunkte als RFC-3339-Text in UTC.

| Tabelle | Wichtige Felder | Migration |
|---|---|---|
| `instance` | id (immer 1), domain, name, description, created_at | 1 |
| `actor` | id, kind (`group` = Verein, `relay`), slug (unveränderlich), ap_id, name, summary, category, register_nr, website, street, postal_code, locality, lat, lon, osm_ref, status (pending, active, suspended), private_key_pem, public_key_pem, created_at, updated_at | 1 |
| `event` | uuid, actor_id, name, content, start_time, end_time, timezone, all_day, status (scheduled, cancelled, postponed), location_name, street, postal_code, locality, lat, lon, published, updated, deleted | 1 |
| `follower` | id, local_actor_id (Verein oder Relay), remote_actor_id (URI), follow_activity_id, created_at | 1 |
| `delivery_job` | id, actor_id (signierender Actor), inbox_url, payload, attempts, next_attempt_at, status (pending, done, failed), last_error, created_at | 1 |
| `account` | id, actor_id, email, pw_hash, is_admin | später |
| `note` | uuid, actor_id, content, in_reply_to, published, deleted | später |
| `remote_actor` | id (URI), inbox, shared_inbox, public_key_pem, fetched_at | später |
| `inbox_item` | activity_id (eindeutig), actor_id, kind, remote_actor, object_json, read | später |
| `received_activity` | activity_id (eindeutig), received_at – Duplikaterkennung (§5.5) | später |
| `report`, `domain_block` | Moderation | später |

Zuordnung zu den früheren deutschen Namen: `vereine` → `actor` (kind `group`),
`konten` → `account`, `termine` → `event`, `mitteilungen` → `note`,
`remote_actors` → `remote_actor`, `follower` → `follower`, `posteingang` →
`inbox_item`, `zustellungen` → `delivery_job`, `meldungen` → `report`,
`domain_blocks` → `domain_block`.

### 5.4 Ausgehende Objekte

**Verein** (gekürzt):

```json
{
  "@context": ["https://www.w3.org/ns/activitystreams", "https://w3id.org/security/v1"],
  "type": "Group",
  "id": "https://vereine.example/v/tv-musterdorf",
  "preferredUsername": "tv-musterdorf",
  "name": "TV Musterdorf 1890 e.V.",
  "summary": "<p>Turnen, Handball, Kinderturnen</p>",
  "inbox": "https://vereine.example/v/tv-musterdorf/inbox",
  "outbox": "https://vereine.example/v/tv-musterdorf/outbox",
  "followers": "https://vereine.example/v/tv-musterdorf/followers",
  "endpoints": { "sharedInbox": "https://vereine.example/inbox" },
  "location": { "type": "Place", "name": "Turnhalle Musterdorf", "latitude": 49.23, "longitude": 7.0 },
  "publicKey": { "id": "https://vereine.example/v/tv-musterdorf#main-key", "owner": "https://vereine.example/v/tv-musterdorf", "publicKeyPem": "..." }
}
```

**Termin:** `type: Event` mit `name`, `startTime`, `endTime`, `timezone`,
`content`, `attributedTo` = Verein, `location` als `Place` mit `address`
(`PostalAddress`) und Koordinaten, `joinMode: external` mit
`externalParticipationUrl` auf die eigene Terminseite (im MVP keine Zusagen per
Föderation). Adressierung `to: Public`, `cc: followers`. Datum und Ort stehen
zusätzlich im `content`, weil Mastodon nur Titel und Link zeigt. Keine Anhänge
vom Typ `Image` (bricht Mobilizon); Banner später erst nach Test.

### 5.5 Eingehende Activities

| Activity | Ziel | Verhalten |
|---|---|---|
| `Follow` | Verein | Automatisch `Accept`, Follower speichern [Spec 7.5] |
| `Follow` | Relay | `Accept`; danach jedes öffentliche neue oder geänderte Event per `Announce` an den Relay-Follower [Konv] |
| `Undo{Follow}` | Verein, Relay | Follower entfernen |
| `Create{Note}` mit Erwähnung oder `inReplyTo` auf eigenes Objekt | Verein | In den Posteingang |
| `Like`, `Announce` | eigenes Objekt | Zähler erhöhen |
| `Update{Person/Group/Service}` | – | Gecachten Actor aktualisieren |
| `Delete` (Objekt oder Actor) | – | Gespeicherte Daten des Absenders löschen |
| `Flag` | Verein oder Objekt | In die Moderationsliste |
| alles andere | – | Mit 202 annehmen und verwerfen |

**Eingang immer:** Signatur prüfen (HTTP Signatures nach
draft-cavage-http-signatures-12, rsa-sha256 [Konv]), keyId-Besitzer muss dem
`actor` der Activity entsprechen, `Digest`-Header prüfen [Konv], `Date` in einem
engen Zeitfenster, Domain-Blockliste anwenden, Duplikate über `id` verwerfen, dann
`202 Accepted` und asynchron verarbeiten.

Hinweis: ActivityPub selbst schreibt kein Authentifizierungsverfahren vor
[Spec B.1]. HTTP Signatures sind eine Mastodon-Konvention, ohne die keine
Föderation mit Mastodon und Mobilizon möglich ist. Ausgehende Zustellungen (§5.6)
werden ebenso signiert [Konv].

### 5.6 Zustellung

- Ziel-Inboxen über `sharedInbox` bündeln, sonst einzelne Inbox.
- Jede Zustellung signiert, Timeout 10 s, Backoff über etwa 3 Tage, danach
  aufgeben; Server mit dauerhaften Fehlern zurückstellen.
- `Update{Event}` bei Änderung, `Delete` mit `Tombstone` bei Löschung,
  `Delete{Group}` wenn ein Verein gelöscht wird.

### 5.7 Betrieb

- Eine Binary, eine Konfigurationsdatei (Domain, Datenpfad, SMTP optional,
  Admin-E-Mail), eine SQLite-Datei; TLS über einen Reverse Proxy wie Caddy.
  Konfiguration im TOML-Format: `domain`, `listen` (Adresse und Port),
  `data_dir` (enthält `clubpub.sqlite` und `saarland.pmtiles`), `admin_email`,
  optional `[smtp]` (host, port, username, password, from) und `debug`
  (Standard `false`; erlaubt Föderation über `http` und mit `localhost`, nur für
  die Entwicklung). `domain` ist ein reiner Hostname ohne Schema und Port. Pfad
  per Kommandozeilenargument, Standard `config.toml`.
- Backup: SQLite-Online-Backup in eine Datei, dazu die Kachel-Datei.
- Datenschutz: kein Tracking, keine externen Skripte, IP-Logs höchstens 7 Tage.

### 5.8 Akzeptanzkriterien

- **AK-01** Ein Mastodon-Konto findet `@tv-musterdorf@vereine.example` per Suche und kann folgen.
- **AK-02** Ein neuer Termin erscheint innerhalb von einer Minute in der
  Mastodon-Timeline des Followers, mit Datum und Ort im Text.
- **AK-03** Eine Mobilizon-Instanz folgt dem Relay und listet den Termin öffentlich.
- **AK-04** Ein Mobilizon-Nutzer folgt einem Verein und sieht dessen Termine.
- **AK-05** Eine Antwort aus Mastodon landet im Posteingang des Vereins.
- **AK-06** Ändern und Löschen eines Termins kommt bei Mastodon und Mobilizon an.
- **AK-07** Die Karte zeigt alle aktiven Vereine und kommenden Termine, filterbar
  nach Kategorie und Datum.
- **AK-08** Der iCal-Feed lässt sich in einen Kalender einbinden.
- **AK-09** Unsignierte oder falsch signierte Anfragen an die Inbox werden mit 401 abgelehnt.
- **AK-10** Installation auf einem frischen Server mit Binary, Konfigurationsdatei
  und Caddy in unter 15 Minuten.

## 6. Quellen

- [GoToSocial-Doku](https://docs.gotosocial.org/en/)
- [superseriousbusiness/activity](https://codeberg.org/superseriousbusiness/activity)
- [superseriousbusiness/httpsig](https://pkg.go.dev/code.superseriousbusiness.org/httpsig)
- [GoActivityPub bei NLnet](https://nlnet.nl/project/GoActivityPub/)
- [activitypub_federation (Rust)](https://docs.rs/activitypub_federation)
- [Mobilizon ActivityPub-Doku](https://docs.mobilizon.org/5.%20Interoperability/1.activity_pub/)
- [FEP-8a8e](https://fediverse.codeberg.page/fep/fep/8a8e/)
- [W3C ActivityPub](https://www.w3.org/TR/activitypub/)
- [Vorgänger-Bericht: Saarland im Fediverse](https://claude.ai/artifact/XjUDgw7pJtXAysop9TRNF2)
