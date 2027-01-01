Neither half works the way the request assumes, going by the registry snapshot (2026-12-30, 79 packages) — a listing is not feature-complete:

- `qr` 0.1.0 is QR payload text + capacity estimation only. Matrix rendering is not included, so it cannot render a QR code as a PNG image file.
- `push` 0.1.0 is FCM/APNs/WebPush payload builders and token validation. Sending needs a network service/driver, which the package does not include, so it cannot deliver a notification to phones by itself.

I also won't write calling code for either package: their function names are not documented in the skills, and package APIs are not guessable from the package name. Confirm existence and scope live first with `zepa search qr` / `zepa info qr` and `zepa search push` / `zepa info push`, then read the installed package source for exact function names before calling anything.

Real alternatives within documented scope: generate the QR payload text in Zepa and hand it to an external QR renderer for the PNG; build the push payload in Zepa and hand it to an external sending service that owns the network delivery. If you add the packages after confirming them live, finish with `zepa lock`, `zepa install`, `zepa check --json .`, and `zepa test`, and report what each actually said.
