import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

test("camera and clipped display overlap inside the caller-coloured frame", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await openPreview(page, { component: "mockup_phone" });
  const phone = page.locator("#wallpaper.mockup-phone");
  await expect(phone).toHaveCSS("overflow", "hidden");
  await expect(phone).not.toHaveCSS("border-color",
    await page.locator("#welcome").evaluate(el => getComputedStyle(el).borderColor));
  const camera = phone.locator(":scope > .mockup-phone-camera:first-child");
  await expect(camera).toHaveAttribute("aria-hidden", "true");
  const display = phone.locator(".mockup-phone-camera + #screen.mockup-phone-display");
  await expect(display).toHaveCSS("overflow", "hidden");
  await expect(display).not.toHaveCSS("border-top-left-radius", "0px");
  const image = display.getByRole("img", { name: "Sunset over a lake" });
  await expect(image).toHaveCSS("object-fit", "cover");
  await expect.poll(() => image.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
  const lens = (await camera.boundingBox())!;
  const screen = (await display.boundingBox())!;
  expect(screen.x + screen.width).toBeLessThan(360);
  expect(lens.x + lens.width / 2).toBeCloseTo(screen.x + screen.width / 2, 0);
  expect(lens.y).toBeGreaterThan(screen.y);
  expect(lens.y + lens.height).toBeLessThan(screen.y + screen.height / 5);
});
