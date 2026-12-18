import { expect, test } from "@playwright/test";

import { computedStyle, example, openPreview } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "hero" });
});

test("content stands alone and the caller can reverse its flex layout", async ({ page }) => {
  const hero = example(page, "overview").locator(".hero");
  await expect(hero.locator(":scope > *")).toHaveCount(1);
  await expect(hero).toHaveCSS("justify-items", "center");
  await expect(hero.getByRole("link")).toHaveAttribute("href", "#collection");
  const rows = page.locator("#collection .hero > .hero-content");
  expect(await computedStyle(rows, "flex-direction")).toEqual(["row", "row-reverse"]);
  await expect(rows.locator(":scope > img")).toHaveCount(2);
});

test("the overlay covers the background below the foreground", async ({ page }) => {
  const hero = page.locator("#lake");
  await expect(hero).toHaveCSS("background-image", /url\(.+svg/);
  const overlay = hero.locator(":scope > #shade.hero-overlay");
  await expect(overlay).toHaveAttribute("aria-hidden", "true");
  await expect(overlay).toHaveCSS("opacity", "0.75");
  expect(await overlay.boundingBox()).toEqual(await hero.boundingBox());
  const content = hero.locator("#shade + #foreground.hero-content");
  await expect(content).toHaveCSS("isolation", "isolate");
  for (const part of [content, overlay]) {
    await expect(part).toHaveCSS("grid-column-start", "1");
    await expect(part).toHaveCSS("grid-row-start", "1");
  }
  await content.getByRole("heading").click({ trial: true });
});
