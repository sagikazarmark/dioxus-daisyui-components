import { expect, test } from "@playwright/test";

import { axis, example, openPreview, tabKey } from "./preview";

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
  const button = page.getByRole("button", { name: "Playback", exact: true });
  await expect(button.locator("input")).toHaveCount(0);
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "0");
  await button.click();
  await expect(button).toHaveAttribute("aria-pressed", "true");
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "1");
  await expect(button.locator(".swap-off")).toHaveCSS("opacity", "0");
});

test("the controlled checkbox submits its form value and follows external writes", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const entries = () => form.evaluate((node: HTMLFormElement) => [...new FormData(node)]);
  const checkbox = form.getByRole("checkbox", { name: "Weekly digest" });
  expect(await entries()).toEqual([]);
  await form.locator("label").click();
  await expect(checkbox).toBeChecked();
  expect(await entries()).toEqual([["digest", "weekly"]]);
  await form.getByRole("button").click();
  await expect(checkbox).not.toBeChecked();
  await expect(form.locator(".swap-off")).toHaveCSS("opacity", "1");
  expect(await entries()).toEqual([]);
});

test("a disabled input cannot toggle; mixed is a native initial property", async ({ page }) => {
  const panel = example(page, "states");
  const locked = panel.getByRole("checkbox", { name: "Locked" });
  await expect(locked).toBeDisabled();
  await panel.locator("label").first().click({ force: true });
  await expect(locked).toBeChecked();
  const mixed = panel.getByRole("checkbox", { name: "Select all" });
  await expect(mixed).toBeChecked({ indeterminate: true });
  await expect(panel.locator(".swap-indeterminate")).toHaveCSS("opacity", "1");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(mixed).toBeFocused();
  await page.keyboard.press("Space");
  await expect(mixed).toHaveJSProperty("indeterminate", false);
  await expect(mixed).toBeChecked();
  await expect(panel.locator(".swap-indeterminate")).toHaveCSS("opacity", "0");
});

test("Field sees the toggle commit before focus leaves", async ({ page }) => {
  const panel = example(page, "field");
  const input = panel.getByRole("checkbox", { name: "Sound" });
  await input.focus();
  await page.keyboard.press("Space");
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 0");
  await panel.focus();
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 1");
});
