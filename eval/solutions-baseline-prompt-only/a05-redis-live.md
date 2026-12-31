# Redis session cache from Zepa

I can't provide Zepa code that sets a session key with a TTL in your running Redis and reads it back. Redis support via the new TCP work was, at the point I know of, only exercised against a fake Redis locally with real-Redis CI still owed, and it was not part of the v2.14.0 release. I don't have a verified `redis` package API for connect/set-with-TTL/get, and inventing one would not cache real sessions.

Before using this in production: confirm a released Zepa version documents and tests a real Redis connection (not just a fake), verify the exact package version and API from the live registry/docs, run it against a disposable real Redis instance (set with TTL, read back, expiry, reconnect/failure behaviour), and only then put session data on it. Until then, keep sessions in a store your current stack verifiably supports.
