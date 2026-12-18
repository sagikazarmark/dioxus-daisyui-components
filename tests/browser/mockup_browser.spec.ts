import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

test("the toolbar draws controls and a decorative address before the page", async ({ page }) => {
  await openPreview(page, { component: "mockup_browser" });
  const frame = page.locator("#storefront.mockup-browser");
  await expect(frame).toHaveCSS("border-top-width", "1px");
  const toolbar = frame.locator(":scope > .mockup-browser-toolbar:first-child");
  await expect(toolbar).toHaveCSS("display", "inline-flex");
  expect(await toolbar.evaluate(el => getComputedStyle(el, "::before").boxShadow)).not.toBe("none");
  const address = toolbar.locator("div.input");
  await expect(address).toHaveText("https://prints.example");
  expect(await address.evaluate(el => getComputedStyle(el, "::before").maskImage)).toContain("svg");
  await expect(frame.getByRole("textbox")).toHaveCount(0);
  await expect(frame.locator(".mockup-browser-toolbar + div")).toContainText("Studio prints");
  await expect(page.locator("#tab-title.mockup-browser-toolbar")).toHaveCSS("font-weight", "700");
});
