# service-watchlist

Owns the `watchlist` and `watchlist_asset` tables in the shared `yield_sync_v1` database, and handles every watchlist
route. Clients never call it directly: server checks the user's login, then forwards `/api/watchlist/...` here
unchanged, with the service key and the user's id.

The tables were first created by service-portfolio. This service takes them over as they are, rows included.

## API

`GET /health` returns `ok` and needs no key. Every other route needs both headers, which server sends:

- `Authorization: Bearer <APP__SERVICE_KEY>` (wrong or missing: 401)
- `X-User-Id: <user id>`, the user server logged in (missing: 400)

Named lists of assets, with the same two headers. A user can have 10, each holding up to 100 assets.

| Method | Path | Body | Returns |
|---|---|---|---|
| GET | `/watchlist` | | the user's watchlists. Add `?cik=`, `?coingecko_id=` or `?asset_id=` for only those holding it |
| POST | `/watchlist` | `{ name }` | 201, the watchlist |
| GET | `/watchlist/:id` | | the watchlist and its assets, looked up with one batch call each to service-asset, service-security and service-cryptocurrency. Assets with candles also get `price` and `changes` (percent per timeframe, from service-candle) |
| PUT | `/watchlist/:id` | `{ name }` | the watchlist |
| DELETE | `/watchlist/:id` | | 204 |
| POST | `/watchlist/:id/asset` | `{ asset_id \| cik \| coingecko_id }` | 201 `{ asset_id }` |
| DELETE | `/watchlist/:id/asset/:asset_id` | | 204 |

Another user's watchlist answers 404, so its id isn't revealed. Errors are `{ "error": "<message>" }`.

## Deploy order

Deploy after server, service-asset, service-security and service-cryptocurrency.

## Configuration

See `.env.example`.

| Variable | Required | |
|---|---|---|
| `APP__DATABASE__URL` | yes | e.g. `mysql://user:password@host:3306/yield_sync_v1` |
| `APP__SERVICE_ASSET__URL` | yes | service-asset, e.g. `http://service-asset.railway.internal:8080` |
| `APP__SERVICE_ASSET__KEY` | yes | service-asset's `APP__SERVICE_KEY` |
| `APP__SERVICE_SECURITY__URL` | yes | service-security, e.g. `http://service-security.railway.internal:8080` |
| `APP__SERVICE_SECURITY__KEY` | yes | service-security's `APP__SERVICE_KEY` |
| `APP__SERVICE_CRYPTOCURRENCY__URL` | yes | service-cryptocurrency, e.g. `http://service-cryptocurrency.railway.internal:8080` |
| `APP__SERVICE_CRYPTOCURRENCY__KEY` | yes | service-cryptocurrency's `APP__SERVICE_KEY` |
| `APP__SERVICE_CANDLE__URL` | no | service-candle, for prices and gains |
| `APP__SERVICE_CANDLE__KEY` | no | service-candle's `APP__SERVICE_KEY` |
| `APP__SERVICE_KEY` | yes | Shared secret. server's `APP__SERVICE_WATCHLIST__KEY` must be the same value |
| `PORT` | no | Defaults to `8080` |

On start it creates the database in the URL (e.g. `yield_sync_v1`) if it doesn't exist yet, so the MySQL user needs
`CREATE` permission on it.

## Tests

```sh
cargo test
```

runs the service key checks, which need no database. For the database tests too, point `APP__DATABASE__URL` at a scratch
database where server and service-asset have set up their tables:

```sh
cargo test -- --include-ignored --test-threads=1
```
