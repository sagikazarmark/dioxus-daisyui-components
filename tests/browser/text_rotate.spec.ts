import { expect, test } from "@playwright/test";

import { example, openPreview } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "text_rotate" }, "running");
});

test("the nested grid counts its entries and inherits the caller's duration", async ({ page }) => {
  for (const [id, count, duration] of [["process", 3, "10s"], ["editions", 6, "6s"]] as const) {
    const root = page.locator(`span#${id}.text-rotate`);
    const grid = root.locator(":scope > span:only-child");
    await expect(grid.locator(":scope > span")).toHaveCount(count);
    await expect(grid).toHaveCSS("animation-name", "rotator");
    await expect(grid).toHaveCSS("animation-duration", duration);
    await expect(grid).toHaveCSS("animation-iteration-count", "infinite");
    await expect(grid).toHaveCSS("animation-timing-function", /^linear\(/);
    expect(await grid.evaluate((el) => getComputedStyle(el).getPropertyValue("--items").trim()))
      .toBe(String(count));
    expect((await grid.boundingBox())!.height / (await root.boundingBox())!.height).toBeCloseTo(count);
  }
  await expect(page.locator("#editions > span")).toHaveCSS("justify-items", "center");
});

test("hover pauses only this grid and leaving resumes it", async ({ page }) => {
  const grid = page.locator("#process > span");
  await page.locator("#process").hover();
  await expect(grid).toHaveCSS("animation-play-state", "paused");
  await expect(page.locator("#editions > span")).toHaveCSS("animation-play-state", "running");
  await page.mouse.move(0, 0);
  await expect(grid).toHaveCSS("animation-play-state", "running");
});

test("reduced motion steps through entries and the sentence has a static equivalent", async ({ page }) => {
  const sentence = example(page, "sentence");
  await expect(sentence.locator(".text-rotate > span > span").nth(1)).toHaveCSS("font-style", "italic");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator("#process > span")).toHaveCSS("animation-timing-function", /^steps\(3/);
  await expect(sentence.locator(".text-rotate[aria-hidden=true]")).toBeHidden();
  await expect(sentence.getByText("artists, designers and collectors.")).toBeVisible();
});
