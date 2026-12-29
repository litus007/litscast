import { defineConfig } from "cf/config";

// litscast.com: a Worker with static assets (public/) and no code of its own,
// on the work account, zone litscast.com. Deploy: docs/website.md.
export default defineConfig({
  worker: {
    name: "litscast-site",
    compatibilityDate: "2026-10-19",
    assets: { notFoundHandling: "404-page", htmlHandling: "auto-trailing-slash" },
    domains: ["litscast.com", "www.litscast.com"],
    observability: { enabled: true },
  },
});
