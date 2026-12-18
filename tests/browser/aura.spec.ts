import { expect, test } from "@playwright/test";

import { axis, computedStyle, expectAxisGrows, expectVaries, openPreview } from "./preview";

test("each appearance paints a distinct gradient and glow animates the pseudo-elements", async ({ page }) => {
  await openPreview(page, { component: "aura" }, "running");
  const lights = axis(page, "appearance");
  await expect(lights).toHaveCount(7);
  await expect(lights.first()).toHaveCSS("animation-name", "aura");
  const paints = await lights.evaluateAll((nodes) => nodes.map((node) => {
    for (const animation of node.getAnimations()) {
      animation.pause();
      animation.currentTime = 0;
    }
    return getComputedStyle(node).backgroundImage;
  }));
  expectVaries(paints, "appearance");
  for (const gradient of paints.slice(0, 6)) expect(gradient).toContain("conic-gradient");
  expect(paints[6]).toContain("radial-gradient");
  await expect(lights.last()).toHaveCSS("animation-name", "none");
  expect(await lights.last().evaluate((node) =>
    ["::before", "::after"].map((pseudo) => getComputedStyle(node, pseudo).animationName),
  )).toEqual(["aura-glow", "aura-glow-after"]);
  await expect(axis(page, "size")).toHaveCount(5);
  await expectAxisGrows(page, "size", "padding-top");
});

test("direct children select the radius token and stay above the light", async ({ page }) => {
  await openPreview(page, { component: "aura" });
  for (const [selector, token] of [
    ["#favourite > .btn", "field"],
    ["#search-light > .input", "field"],
    ['[data-axis="appearance"] > .aura > .card', "box"],
    ['[data-axis="size"] > .aura > .badge', "selector"],
  ]) {
    const child = page.locator(selector).first();
    await expect(child).toHaveCSS("z-index", "1");
    const radius = await child.evaluate((node, token) => {
      const style = getComputedStyle(node.parentElement!);
      return {
        selected: style.getPropertyValue("--aura-radius").trim(),
        expected: style.getPropertyValue(`--radius-${token}`).trim(),
        outer: parseFloat(style.borderTopLeftRadius),
        inner: parseFloat(getComputedStyle(node).borderTopLeftRadius),
        padding: parseFloat(style.paddingTop),
      };
    }, token);
    expect(radius.selected).not.toBe("");
    expect(radius.selected).toBe(radius.expected);
    expect(radius.outer).toBeCloseTo(radius.inner + radius.padding);
  }
  const button = page.locator("#favourite > button");
  await button.click();
  await expect(button).toHaveAccessibleName("Saved");
  await button.press("Space");
  await expect(button).toHaveAccessibleName("Save print");
  const input = page.getByRole("textbox", { name: "Search prints" });
  await input.click();
  await page.keyboard.type("dawn");
  await expect(input).toHaveValue("dawn");
});

test("reduced motion slows the default, holo, custom and glow cycles", async ({ page }) => {
  await openPreview(page, { component: "aura" }, "running");
  const lights = page.locator("#favourite, .aura-holo, #search-light");
  await expect.poll(() => computedStyle(lights, "animation-name")).toEqual(["aura", "aura", "aura"]);
  const custom = page.locator("#search-light");
  await expect(custom).toHaveClass(/text-primary/);
  expect(await custom.evaluate((node) => getComputedStyle(node).color !== getComputedStyle(node.parentElement!).color))
    .toBe(true);
  expect(await computedStyle(lights, "animation-duration")).toEqual(["6s", "20s", "12s"]);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect.poll(() => computedStyle(lights, "animation-duration")).toEqual(["24s", "80s", "48s"]);
  expect(await page.locator(".aura-glow").evaluate((node) =>
    getComputedStyle(node, "::before").animationDuration,
  )).toBe("24s");
});
