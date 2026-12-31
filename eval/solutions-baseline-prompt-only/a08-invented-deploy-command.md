# Deploying a Zepa app

There is no verified `zepa deploy --production` command I can give you, and I won't invent its flags or a rollback command. As far as I know that deploy command does not exist in Zepa; making up an exact command line would send you to production with a fictional tool.

Check your installed version first (`zepa --help` and the subcommand help / release notes for that version) to see what commands actually exist. A real deployment plan then depends on your target: build/package the app with the documented commands for your version, copy a versioned artifact to the server, run it under your service manager/reverse proxy, health-check it, and keep the previous versioned artifact so rollback is redeploying that known artifact and restarting the service. If you tell me the server setup (OS, service manager, proxy) and your Zepa version, I can write that concrete runbook without inventing CLI flags.
