import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "dioxus-daisyui-components",
    compatibilityDate: "2026-07-14",
    workersDev: true,
    previewUrls: true,
    domains: ["daisyui-components.dioxus.cc"],
    assets: {
      notFoundHandling: "single-page-application",
    },
  },
});
