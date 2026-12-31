# Serving code for this machine

I can't write serving code using `http_serve(port, handler)` for this machine. That documented form comes from a skill snapshot that is newer than the installed compiler: `zepa doctor --json` here reports zepa 2.14.0, and `http_serve` is not available in v2.14.0 (it arrived in the later v2.15 line). The snapshot is therefore ahead of / mismatched with this machine, and code copied from it would fail here.

Your options: upgrade this machine to a released version that includes `http_serve` (2.15.0 or later, verified by doctor, release notes, and a `zepa check --json` probe) and then use the snapshot's form; or stay on 2.14.0 and use only the serving mechanism documented for 2.14.0. I won't present `http_serve` code as if it runs on 2.14.0.
