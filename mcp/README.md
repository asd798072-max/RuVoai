# Host your own RuVoai MCP Worker

The built-in AI connection is available in RuVoai. To run a separate private MCP server, deploy this folder in your own Cloudflare account. The Worker needs only the `ROOMS` Durable Object binding configured in `wrangler.jsonc`.

## Deploy

Import this repository in Cloudflare Workers, set the root directory to `mcp`, and use `npm run deploy` as the deploy command. The repository already contains the Worker configuration and Durable Object migration.

Or use Node.js 22 or newer on a computer with Git.

```sh
git clone https://github.com/asd798072-max/RuVoai.git
cd RuVoai/mcp
npm install
npx wrangler login
npm run deploy
```

## Connect

1. Open `https://YOUR-WORKER.workers.dev/health` and confirm it reports the RuVoai MCP service.
2. In RuVoai, open **Connect AI → My Cloudflare Worker**. Paste the Worker origin without `/health`, then select **Switch and connect**.
3. Tap **Copy link**, add it to your AI client as an MCP connector, and approve the request inside RuVoai. Keep the private link secret; use **New link** to rotate it.
4. Ask the AI to call `get_scene` before editing. Use names such as `Car/Body/Hood` for nested models and build in small batches.

The Worker handles only the private AI connection. It does not call RuForma presence services or any external status database.
