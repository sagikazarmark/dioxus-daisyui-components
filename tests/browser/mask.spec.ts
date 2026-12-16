import { expect, test } from "@playwright/test";

import { axis, computedStyle, expectVaries, openPreview } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "mask" });
});

test("every shape paints a different SVG mask", async ({ page }) => {
  const masks = axis(page, "shape");
  const images = await computedStyle(masks, "mask-image");
  expect(images).toHaveLength(14);
  expectVaries(images, "shape");
  for (const image of images) expect(image).toContain("data:image/svg+xml");
  await expect(masks.first()).toHaveCSS("mask-repeat", "no-repeat");
});

test("half masks double the image and crop at logical edges", async ({ page }) => {
  const halves = axis(page, "half");
  const positions = async () => (await computedStyle(halves, "mask-position")).map(parseFloat);
  expect((await computedStyle(halves, "mask-size")).map((s) => s.split(" ")[0]))
    .toEqual(["contain", "200%", "200%"]);
  expect(await positions()).toEqual([50, 0, 100]);
  await page.locator('[data-axis="half"]').evaluate((row) => row.setAttribute("dir", "rtl"));
  expect(await positions()).toEqual([50, 100, 0]);
});

test("caller content, dimensions and image semantics survive masking", async ({ page }) => {
  const mask = page.locator("#landscape");
  await expect(mask).toHaveCSS("width", "96px");
  await expect(mask).not.toHaveCSS("mask-image", "none");
  const image = mask.getByRole("img", { name: "The sun above two mountain peaks" });
  await expect(image).toHaveJSProperty("complete", true);
  expect(await image.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
  await expect(page.locator('.mask[data-owner="caller"]')).toHaveText("JD");
});
