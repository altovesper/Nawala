# Deploy

Nawala's web playground is static (the core runs as WebAssembly in a Web Worker) and is served at https://nawala.scripta.web.id. The axum API is not deployed.

The server is the SCRIPTA home box (Arch Linux) behind a Cloudflare Tunnel. Caddy listens on
`127.0.0.1:80` with one `http://:80` site; every demo host is a `handle` block in
`/etc/caddy/scripta-demos.caddy`, imported once into that site. The tunnel route for
`nawala.scripta.web.id` points at `http://localhost:80`.

## Layout on the server

| Path | What |
|---|---|
| `/data/sites/nawala` | Output of `npm run build` in `web/` (`web/dist`), served by Caddy as static files |

## One-time setup

As root, add `deploy/Caddyfile.nawala` to `/etc/caddy/scripta-demos.caddy`, then `caddy validate`
and `systemctl reload caddy`.

## Update

```bash
bash deploy/deploy.sh
```

The build needs Rust with the `wasm32-unknown-unknown` target and a matching `wasm-bindgen-cli` (see the main README).
