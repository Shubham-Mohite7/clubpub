# Aufgaben

Jede Aufgabe verweist auf ihren Abschnitt in `docs/spec.md`. Reihenfolge je
Aufgabe: Spec prüfen/ergänzen → Test (AK-xx aus §5.8 aktivieren oder
Einzeltest schreiben) → Code. Status: `[ ]` offen, `[~]` Gerüst/Stub vorhanden,
`[x]` erledigt.

## 0. Gerüst

- [x] Projektgerüst, Lizenz, CI, Dockerfile – §2.2, ADR 0002–0006
- [x] Health-Endpoint `GET /healthz` – §5.2
- [x] Erstes Schema: `instance`, `actor`, `event`, `follower`, `delivery_job` – §5.3
- [~] WebFinger-Stub (Parsen von `acct:`, noch keine Actor-Suche) – §5.2
- [ ] Lizenzprüfung der Abhängigkeiten automatisieren (`cargo deny`) – §2.2, ADR 0003
- [ ] Offene Fragen Q-01 bis Q-03 klären – §0.3

## 1. MVP-Features (§4)

### F-01 Verein als Group-Actor, folgbar aus Mastodon und Mobilizon – §4, §5.2, §5.4, §5.5

- [~] Group-Objekt nach §5.4 serialisieren (`federation::actors`) – §5.4
- [ ] Schlüsselpaar (RSA 2048) beim Anlegen eines Vereins erzeugen – §5.3, §5.5
- [ ] `GET /v/{slug}` mit Content Negotiation (HTML / AS2) – §5.2
- [~] WebFinger: `acct:slug@domain` auf Actor auflösen [Konv] – §5.2 → **AK-01**
- [~] NodeInfo 2.1 [Konv] – §5.2
- [~] Inbox `POST /v/{slug}/inbox` und Shared Inbox `POST /inbox` mit
      Signaturprüfung [Konv], 401 bei fehlender/falscher Signatur – §5.5 → **AK-09**
- [ ] Domain-Blockliste und Duplikaterkennung (`received_activity`) im Eingang – §5.3, §5.5
- [ ] `Follow` → automatisches `Accept`, Follower speichern; `Undo{Follow}` – §5.5 → **AK-01**, **AK-04**
- [~] Outbox als `OrderedCollection`, seitenweise – §5.2
- [~] Followers/Following nur mit `totalItems` – §5.2
- [ ] `Update{Person/Group/Service}` aktualisiert `remote_actor`-Cache – §5.5
- [ ] `Delete` eines fremden Actors/Objekts löscht dessen Daten – §5.5

### F-02 Termine (Event nach FEP-8a8e, Mobilizon-kompatibel) – §4, §5.4, §5.6

- [~] Event-Objekt nach §5.4 (`joinMode: external`, Datum/Ort im `content`) – §5.4
- [ ] Termin anlegen/ändern/löschen in der Weboberfläche – §5.1, §5.3
- [ ] `Create{Event}` an Follower, `Update{Event}`, `Delete` mit `Tombstone` – §5.6 → **AK-02**, **AK-04**, **AK-06**
- [ ] `GET /e/{uuid}` mit Content Negotiation – §5.2
- [~] Eigene Zustell-Queue: Jobs anlegen, sharedInbox bündeln, signiert senden,
      Timeout 10 s, Backoff ~3 Tage – §5.6, ADR 0004 → **AK-02**

### F-03 Mitteilungen (Note) – §4, §5.3

- [ ] Tabelle `note` (Migration) – §5.3
- [ ] Mitteilung anlegen und als `Create{Note}` föderieren – §5.4, §5.6
- [ ] `GET /n/{uuid}` mit Content Negotiation – §5.2

### F-04 Karte und Liste mit Filter (Kategorie, Ort, Datum) – §4, §5.2

- [~] Startseite mit MapLibre GL und PMTiles – §2.2, ADR 0006
- [~] `GET /karte.geojson` mit aktiven Vereinen und kommenden Terminen – §5.2 → **AK-07**
- [ ] Filter nach Kategorie, Ort, Datum (Karte und Liste) – §4 → **AK-07**
- [ ] Kachel-Datei Saarland erzeugen und Anleitung prüfen – §2.2, ADR 0006

### F-05 iCal- und RSS-Feed je Verein und global – §4, §5.2

- [~] `GET /v/{slug}.ics`, `GET /termine.ics` (RFC 5545) – §5.2 → **AK-08**
- [~] `GET /v/{slug}.rss` – §5.2

### F-06 Posteingang für Erwähnungen und Antworten – §4, §5.5

- [ ] Tabelle `inbox_item` (Migration) – §5.3
- [ ] `Create{Note}` mit Erwähnung oder `inReplyTo` auf eigenes Objekt speichern – §5.5 → **AK-05**
- [ ] `Like`/`Announce` zählen – §5.5
- [ ] Ansicht Posteingang im Vereinskonto – §5.1

### F-07 Vereinsregistrierung mit Selbsterklärung, Freischaltung durch Admin – §4, §5.1

- [ ] Tabelle `account` (Migration), Passwörter mit Argon2id – §5.1, §5.3
- [ ] Registrierung mit Selbsterklärung, Status `pending` – §5.1, §5.3
- [ ] Freischaltung durch Instanz-Admin (`active`), Sperren (`suspended`) – §5.1
- [ ] Login/Logout, Sitzungen – §5.1

### F-08 Moderation: Melden, Sperren, Server blockieren – §4, §5.5

- [ ] Tabellen `report`, `domain_block` (Migration) – §5.3
- [ ] Eingehendes `Flag` in die Moderationsliste – §5.5
- [ ] Admin: Vereine sperren, Server blockieren – §5.1

### F-09 Relay-Actor für Mobilizon-Instanzen – §4, §5.2, §5.5

- [~] `GET /relay`, `POST /relay/inbox` [Konv] – §5.2
- [ ] `Follow` an Relay → `Accept`; neue/geänderte öffentliche Events per `Announce` – §5.5 → **AK-03**

## 2. Betrieb – §5.7

- [~] Konfigurationsdatei (TOML) laden – §5.7
- [ ] SQLite-Online-Backup – §5.7
- [ ] IP-Logs höchstens 7 Tage, kein Tracking – §5.7
- [ ] Installationsanleitung mit Caddy, Ziel unter 15 Minuten – §5.7 → **AK-10**

## 3. Akzeptanzkriterien → Tests (§5.8)

| AK | Test in `tests/acceptance.rs` | Status |
|---|---|---|
| AK-01 | `ak01_mastodon_findet_verein_per_suche_und_kann_folgen` | ignoriert |
| AK-02 | `ak02_neuer_termin_erscheint_binnen_einer_minute_mit_datum_und_ort` | ignoriert |
| AK-03 | `ak03_mobilizon_instanz_folgt_relay_und_listet_termin` | ignoriert |
| AK-04 | `ak04_mobilizon_nutzer_folgt_verein_und_sieht_termine` | ignoriert |
| AK-05 | `ak05_antwort_aus_mastodon_landet_im_posteingang` | ignoriert |
| AK-06 | `ak06_aendern_und_loeschen_eines_termins_wird_zugestellt` | ignoriert |
| AK-07 | `ak07_karte_zeigt_aktive_vereine_und_kommende_termine_filterbar` | ignoriert |
| AK-08 | `ak08_ical_feed_laesst_sich_einbinden` | ignoriert |
| AK-09 | `ak09_unsignierte_oder_falsch_signierte_inbox_anfragen_ergeben_401` | ignoriert |
| AK-10 | `ak10_installation_in_unter_15_minuten` | ignoriert (manuelle Prüfung) |

## Phase 2 und 3

Siehe §4. Nicht Teil des MVP; Zusagen per `Join` hängen von Q-01 (§0.3) ab.
