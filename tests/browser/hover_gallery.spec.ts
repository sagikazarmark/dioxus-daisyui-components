import { expect, test } from "@playwright/test";

import { computedStyle, openPreview } from "./preview";

test("hover reveals are instantaneous with either motion preference", async ({ page }) => {
  await openPreview(page, { component: "hover_gallery" }, "running");
  const image = page.locator("#duo > img").last();
  for (const reducedMotion of ["no-preference", "reduce"] as const) {
    await page.emulateMedia({ reducedMotion });
    await page.locator("#duo").hover();
    await expect(image).toHaveCSS("transition-duration", "0s");
    await expect(image).toHaveCSS("animation-name", "none");
    await expect(image).toHaveCSS("opacity", "1");
    await page.mouse.move(0, 0);
    await expect(image).toHaveCSS("opacity", "0");
  }
});

test("horizontal regions reveal different images and restore the cover on exit", async ({ page }) => {
  await openPreview(page, { component: "hover_gallery" });
  const gallery = page.locator("figure#proofs");
  await expect(gallery).toHaveAccessibleName("Lake print proofs");
  const images = gallery.locator(":scope > img");
  const pair = page.locator("#duo > img");
  await expect(pair.last()).toHaveAttribute("loading", "lazy");
  expect(await images.evaluateAll((nodes) => nodes.map((node) => node.getAttribute("alt"))))
    .toEqual(["Lake at dawn", "Indigo night", "Turquoise lagoon", "Amber sunset"]);
  expect(await computedStyle(images, "opacity")).toEqual(["1", "0", "0", "0"]);
  const box = (await gallery.boundingBox())!;
  for (const index of [1, 2, 3]) {
    await gallery.hover({ position: { x: box.width * (index - 0.5) / 3, y: box.height / 2 } });
    await expect(images.first()).toHaveCSS("display", "none");
    await expect(images.nth(index)).toHaveCSS("opacity", "1");
    expect((await images.nth(index).boundingBox())!.width).toBeCloseTo(box.width, 0);
    expect(await computedStyle(pair, "opacity")).toEqual(["1", "0"]);
  }
  await page.mouse.move(0, 0);
  await expect(images.first()).toBeVisible();
  expect(await computedStyle(images, "opacity")).toEqual(["1", "0", "0", "0"]);
  await page.locator("#duo").hover();
  await expect(pair.last()).toHaveCSS("opacity", "1");
  await expect(images.first()).toBeVisible();
});

test("ten local prints load and give the last alternate its own region", async ({ page }) => {
  await openPreview(page, { component: "hover_gallery" });
  const gallery = page.locator("#series");
  const images = gallery.locator(":scope > img");
  await expect(images).toHaveCount(10);
  await images.evaluateAll((nodes: HTMLImageElement[]) => Promise.all(nodes.map((img) => img.decode())));
  expect(await images.evaluateAll((nodes: HTMLImageElement[]) =>
    nodes.every((img) => new URL(img.currentSrc).origin === location.origin && img.naturalWidth > 0),
  )).toBe(true);
  const box = (await gallery.boundingBox())!;
  await gallery.hover({ position: { x: box.width * 0.95, y: box.height / 2 } });
  await expect(images.last()).toHaveCSS("opacity", "1");
});

test.describe("touch", () => {
  test.use({ hasTouch: true });

  test("the cover and product details are available without hovering", async ({ page }) => {
    await openPreview(page, { component: "hover_gallery" });
    await expect(page.locator("#duo > img:first-child")).toHaveCSS("opacity", "1");
    await expect(page.getByText("Two archival prints in moss and rose.")).toBeVisible();
  });
});
