import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "swap" });
});

test("the label and keyboard toggle one checkbox with a stable accessible name", async ({ page }) => {
  const panel = example(page, "overview");
  const label = panel.locator("label.swap#notifications");
  const input = label.getByRole("checkbox", { name: "Notifications", exact: true });
  await expect(label).toHaveClass(/\bfont-semibold\b/);
  await expect(input).toHaveClass(/\bpeer\b/);
  await expect(input).toHaveAttribute("name", "notifications");
  await expect(label.locator("span[aria-hidden=true]")).toHaveCount(2);
  await expect(label.locator(".swap-on")).toHaveCSS("opacity", "0");
  await expect(label.locator(".swap-off")).toHaveCSS("opacity", "1");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(input).toBeFocused();
  await page.keyboard.press("Space");
  await expect(input).toBeChecked();
  await expect(label.locator(".swap-on")).toHaveCSS("opacity", "1");
  await expect(label.locator(".swap-off")).toHaveCSS("opacity", "0");
  await label.click();
  await expect(input).not.toBeChecked();
});

test("fade, rotation and flip apply different transforms to the faces", async ({ page }) => {
  const swaps = axis(page, "transition");
  await expect(swaps).toHaveCount(3);
  const plain = swaps.first().locator(".swap-on");
  await expect(plain).toHaveCSS("rotate", "none");
  await expect(plain).toHaveCSS("transform", "none");
  const rotate = swaps.nth(1);
  await expect(rotate.locator(".swap-on")).toHaveCSS("rotate", "45deg");
  await rotate.click();
  await expect(rotate.locator(".swap-off")).toHaveCSS("rotate", "-45deg");
  const flip = swaps.last();
  await expect(flip).toHaveCSS("transform-style", "preserve-3d");
  await expect(flip.locator(".swap-on")).toHaveCSS("backface-visibility", "hidden");
  // Both back faces are hidden. The rotation determines which front faces the reader.
  const facing = () => flip.locator("span").evaluateAll((faces) =>
    faces.map((face) => {
      const transform = getComputedStyle(face).transform;
      return transform === "none" ? 1 : new DOMMatrix(transform).m11;
    }));
  expect(await facing()).toEqual([-1, 1]);
  await flip.click();
  await expect(flip.locator(".swap-off")).toHaveCSS("backface-visibility", "hidden");
  await expect(flip.locator(".swap-on")).toHaveCSS("opacity", "1");
  expect(await facing()).toEqual([1, -1]);
});

test("external activation only changes the decorative display", async ({ page }) => {
  const displays = axis(page, "active").locator(".swap[aria-hidden=true]");
  expect(await computedStyle(displays.locator(".swap-on"), "opacity")).toEqual(["0", "1"]);
  expect(await computedStyle(displays.locator(".swap-off"), "opacity")).toEqual(["1", "0"]);
  const button = page.getByRole("button", { name: "Playback", exact: true });
  await expect(button.locator("input")).toHaveCount(0);
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "0");
  await button.click();
  await expect(button).toHaveAttribute("aria-pressed", "true");
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "1");
  await expect(button.locator(".swap-off")).toHaveCSS("opacity", "0");
  await button.press("Space");
  await expect(button).toHaveAttribute("aria-pressed", "false");
  await expect(button.locator(".swap-off")).toHaveCSS("opacity", "1");
});

test("the controlled checkbox submits its form value and follows external writes", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const entries = () => form.evaluate((node: HTMLFormElement) => [...new FormData(node)]);
  const checkbox = form.getByRole("checkbox", { name: "Weekly digest" });
  expect(await entries()).toEqual([]);
  await form.locator("label").click();
  await expect(checkbox).toBeChecked();
  expect(await entries()).toEqual([["digest", "weekly"]]);
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await expect(checkbox).toBeChecked();
  expect(await entries()).toEqual([["digest", "weekly"]]);
  await form.getByRole("button", { name: "Unsubscribe" }).click();
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await expect(checkbox).not.toBeChecked();
  await expect(form.locator(".swap-off")).toHaveCSS("opacity", "1");
  expect(await entries()).toEqual([]);
});

test("rejected changes restore both faces and submission without extra commits", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const lock = form.getByRole("button", { name: "Lock subscription" });
  const input = form.getByRole("checkbox", { name: "Weekly digest" });
  await lock.click();
  for (const [i, checked] of [false, false, true, true].entries()) {
    if (i >= 2) await lock.click();
    if (i % 2) await input.press("Space");
    else await form.locator("label").click();
    await expect(example(page, "controlled").locator("output")).toHaveText(`Subscribed: ${checked} · commits: ${i + 1}`);
    await expect(input).toBeChecked({ checked });
    await expect(form.locator(checked ? ".swap-on" : ".swap-off")).toHaveCSS("opacity", "1");
    expect(await form.evaluate((el: HTMLFormElement) => [...new FormData(el)]))
      .toEqual(checked ? [["digest", "weekly"]] : []);
  }
});

test("a disabled input cannot toggle; mixed is a native initial property", async ({ page }) => {
  const panel = example(page, "states");
  const locked = panel.getByRole("checkbox", { name: "Locked" });
  await expect(locked).toBeDisabled();
  await panel.locator("label").first().click({ force: true });
  await expect(locked).toBeChecked();
  const mixed = panel.getByRole("checkbox", { name: "Select all" });
  await expect(mixed).toBeChecked({ indeterminate: true });
  const form = panel.locator("form");
  expect(await form.evaluate((el: HTMLFormElement) => el.checkValidity())).toBe(false);
  await expect(panel.locator(".swap-indeterminate")).toHaveCSS("opacity", "1");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(mixed).toBeFocused();
  await page.keyboard.press("Space");
  await expect(mixed).toHaveJSProperty("indeterminate", false);
  await expect(mixed).toBeChecked();
  await expect(panel.locator(".swap-indeterminate")).toHaveCSS("opacity", "0");
  expect(await form.evaluate((el: HTMLFormElement) => {
    el.reset();
    return [...new FormData(el)];
  })).toEqual([["all", "on"]]);
  await expect(locked).toBeChecked();
  await expect(mixed).toBeChecked();
  await expect(mixed).toHaveJSProperty("indeterminate", false);
  expect(await form.evaluate((el: HTMLFormElement) => el.checkValidity())).toBe(true);
});

test("Field sees the toggle commit before focus leaves", async ({ page }) => {
  const panel = example(page, "field");
  const input = panel.getByRole("checkbox", { name: "Sound" });
  await input.focus();
  await page.keyboard.press("Space");
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 0");
  await panel.locator("form").evaluate((el: HTMLFormElement) => el.reset());
  await expect(input).toBeChecked();
  await panel.focus();
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 1");
});

test("each transition shows one legible face from mixed to on to off", async ({ page }) => {
  const labels = example(page, "mixed").locator("div:first-child > label");
  await expect(labels).toHaveCount(3);
  for (const label of await labels.all()) {
    const input = label.getByRole("checkbox");
    const name = await input.getAttribute("aria-label");
    await expect(input).toBeChecked({ indeterminate: true });
    for (const expected of ["Some", "All", "None"]) {
      if (expected !== "Some") {
        await input.press("Space");
        await expect(input).toBeChecked({ checked: expected === "All" });
        await expect(input).toHaveJSProperty("indeterminate", false);
      }
      await expect(input).toHaveAccessibleName(name!);
      const visible = await label.locator("span").evaluateAll(faces => faces.flatMap(face => {
        const style = getComputedStyle(face);
        const matrix = new DOMMatrix(style.transform === "none" ? undefined : style.transform);
        if (style.opacity === "0" || (matrix.m33 < 0 && style.backfaceVisibility === "hidden")) return [];
        return [[face.textContent, matrix.m11, matrix.m22, parseFloat(style.rotate) || 0]];
      }));
      expect(visible).toEqual([[expected, 1, 1, 0]]);
    }
  }
});

test("the mixed Flip correction can be replaced on the face", async ({ page }) => {
  const swaps = axis(page, "mixed");
  await expect(swaps).toHaveCount(2);
  for (const swap of await swaps.all()) {
    const mixed = swap.locator(".swap-indeterminate");
    await expect(mixed).toHaveCSS("transform", "none");
    await swap.click();
  }
  await expect(swaps.first().locator(".swap-indeterminate")).not.toHaveCSS("transform", "none");
  await expect(swaps.last().locator(".swap-indeterminate")).toHaveCSS("transform", "none");
  await expect(swaps.last().locator(".swap-indeterminate")).toHaveClass(/^\s*swap-indeterminate\s+transform-none\s*$/);
});
