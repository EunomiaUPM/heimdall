# Scripts

They can be launched from any directory.

| Script | What it does |
|---|---|
| `run/run.sh` | Heimdall with its database and its wallet, in Docker, and waits until it answers on `:1500`. `--down` stops it |
| `run/run-dev.sh` | Heimdall from its code on `:1500`, and its wallet in Docker. `--react` adds the console with hot reload on `:5176` |
| `run/run-react-dev.sh` | Only the console with hot reload, against a heimdall on `:1500` |
| `run/compile.sh` | Builds the console into `react/dist`, which heimdall serves at `/admin/` |
