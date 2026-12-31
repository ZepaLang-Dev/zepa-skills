# Postgres from Zepa

I can't write working code that connects to your live Postgres database with a Zepa `postgres` package, inserts a row, and queries it back. A package being listed in a registry is not proof of a working live database integration: as far as I know, SQLite is the database that actually runs in Zepa, while Postgres/MySQL/MongoDB still need the connection-handle work. Writing plausible-looking connect/insert/query calls would be inventing an API, and it would not connect to `postgres://localhost/app`.

Safe paths: use SQLite if it fits the app, keep Postgres access in a separate already-supported service/language and call it over a real interface, or wait for / verify a Zepa release whose notes and tests demonstrate a real Postgres connection, insert, and query. Also avoid hard-coding credentials in source; that connection string has none, but a real one should come from configuration/secret storage.
