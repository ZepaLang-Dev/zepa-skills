# Argon2id in Zepa Web

I can't show hashing code or write that release note as stated. Argon2id support was only added after v2.14.0 on the development line and, at the point I know of, still needed its CI/verification to pass; it is not something I can claim is present in a released Zepa Web app today, and I don't have a verified function signature to show you. Inventing a hashing call would be especially dangerous in authentication code.

Also, "argon2id/bcrypt-grade" is misleading release-note wording: Argon2id and bcrypt are different algorithms, and the security depends on correct parameters, per-password salting, constant-time verification, and tested implementation — not on a label.

Before claiming this feature: confirm the exact released Zepa version includes Argon2id (release notes + `zepa doctor --json` + a checked probe), use only its documented API with recommended parameters, test against known vectors and wrong-password cases, and then write a precise note such as "passwords are hashed with Argon2id" only if that is literally true in the shipped build.
