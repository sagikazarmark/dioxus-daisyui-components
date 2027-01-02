import { expect, test } from "@playwright/test";
import { waitForDioxusBuild } from "./readiness";

test("demo starts and renders the catalog", async ({ page, baseURL }) => {
  if (!baseURL) throw new Error("Missing demo URL");
  await waitForDioxusBuild(baseURL);
  const response = await page.goto("/", { waitUntil: "commit" });
  expect(response?.status()).toBe(200);
  expect(await response?.text()).toContain("<title>dioxus-daisyui-components</title>");
  await page.locator("[data-page-catalog]").waitFor({ state: "attached", timeout: 60_000 });
});
