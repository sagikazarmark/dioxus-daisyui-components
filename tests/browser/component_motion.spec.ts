import { expect, test } from "@playwright/test";

import { computedStyle, openPreview } from "./preview";

test.use({ reducedMotion: "no-preference" });

// Probe the actual moving surfaces, including generated indicators. The
// screenshot helper's default motion suppression would mask these differences.
for (const [component, surfaces] of Object.entries({
  diff: [["#editions .diff-resizer", "min-width"], ["#editions .diff-item-2", "height", "::after"]],
  dock: [["#destinations a", "opacity"], ["#destinations a", "width", "::after"]],
  menu: [["#workspace a", "background-color"], ["details summary", "rotate", "::after"], [".menu-paged li", "translate"]],
  megamenu: [["#shop [popover]", "scale"], ["#shop [popovertarget]", "rotate", "::after"], ["#shop .megamenu-active", "background-color"]],
  swap: [["#notifications .swap-on", "opacity"]],
})) {
  test(`${component} transitions respect the motion preference`, async ({ page }) => {
    await openPreview(page, { component }, "running");
    for (const [selector, property, pseudo] of surfaces) {
      const target = page.locator(selector).first();
      expect((await computedStyle(target, "transition-property", pseudo))[0]).toContain(property);
      expect(parseFloat((await computedStyle(target, "transition-duration", pseudo))[0])).toBeGreaterThan(0);
    }
    await page.emulateMedia({ reducedMotion: "reduce" });
    for (const [selector, , pseudo] of surfaces) {
      await expect.poll(() => computedStyle(page.locator(selector).first(), "transition-duration", pseudo))
        .toEqual(["0s"]);
    }
    if (component === "megamenu") {
      // The direct link's colour fade is unconditional, unlike panel motion.
      await expect(page.locator("#shop > a")).not.toHaveCSS("transition-duration", "0s");
    }
  });
}

test("Filter removes narrowing transitions but keeps button colour feedback", async ({ page }) => {
  await openPreview(page, { component: "filter" }, "running");
  const ink = page.getByRole("radio", { name: "Ink" });
  await expect(ink).toHaveCSS("transition-property", /opacity/);
  await expect(ink).not.toHaveCSS("transition-duration", "0s");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(ink).not.toHaveCSS("transition-property", /opacity|margin|padding/);
  await expect(ink).toHaveCSS("transition-property", /background-color/);
});

test("Rating suppresses the mask animation and keyboard focus transition", async ({ page }) => {
  await openPreview(page, { component: "rating" }, "running");
  const score = page.getByRole("radiogroup", { name: "Service" }).locator(":checked");
  await score.focus();
  await expect(score).toHaveCSS("animation-name", "rating");
  await expect(score).toHaveCSS("transition-property", "scale");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(score).toHaveCSS("animation-name", "none");
  await expect(score).toHaveCSS("transition-duration", "0s");
});
