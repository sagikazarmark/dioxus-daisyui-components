import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { axisTriggers, example, openPreview, tabKey } from "./preview";

test("closed and revealed actions pass axe at their final opacity", async ({ page }) => {
  // Axe's focus probes can start a transition during the contrast scan.
  await openPreview(page, { component: "fab" });
  const scan = async () => {
    const results = await new AxeBuilder({ page }).include("[data-example-content]").analyze();
    expect(results.violations).toEqual([]);
  };
  await scan();
  for (const trigger of await page.locator(".fab > button:first-child").all()) {
    await trigger.focus();
    await scan();
  }
});

test("the first button takes pointer focus and only revealed actions enter Tab order", async ({ page }) => {
  await openPreview(page, { component: "fab" });
  const dial = page.locator("#create.fab");
  await expect(dial).toHaveCSS("position", "fixed");
  await expect(dial).toHaveClass(/gap-3/);
  const trigger = dial.locator(':scope > button[type="button"][tabindex="0"]:first-child');
  await expect(trigger).toHaveAccessibleName("Create");
  const actions = dial.locator(":scope > div > button");
  await expect(actions).toHaveCount(2);
  await expect(actions.first()).toBeHidden();
  await trigger.click();
  await expect(trigger).toBeFocused();
  await expect(actions.first()).toBeVisible();
  await dial.getByRole("button", { name: "New Note" }).click();
  await expect(example(page, "overview").locator("output")).toHaveText("Note");
  await example(page, "overview").focus();
  await expect(actions.last()).toBeHidden();
  await page.keyboard.press(tabKey(page));
  await expect(trigger).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await expect(actions.first()).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await expect(actions.last()).toBeFocused();
  await page.keyboard.press("Space");
  await expect(example(page, "overview").locator("output")).toHaveText("Folder");
  await page.keyboard.press(tabKey(page));
  await expect(actions.first()).toBeHidden();
});

test("both replacements show keyboard focus on entry and return", async ({ page }) => {
  await openPreview(page, { component: "fab" });
  for (const id of ["zoom", "publish"]) {
    const dial = page.locator(`#${id}`);
    const trigger = dial.locator(":scope > button:first-child");
    const replacement = dial.locator(":scope > :nth-child(2)");
    const previous = id === "zoom"
      ? axisTriggers(page, "arrangement").last()
      : axisTriggers(page, "focus").last();
    await previous.focus();
    await page.keyboard.press(tabKey(page));
    await expect(trigger).toBeFocused();
    await expect(replacement).toHaveCSS("outline-style", "solid");
    await expect(replacement).toHaveCSS("outline-width", "2px");
    await expect(replacement).toHaveCSS("outline-offset", "2px");
    await page.keyboard.press(tabKey(page));
    await expect(replacement).toHaveCSS("outline-style", "none");
    await page.keyboard.press(`Shift+${tabKey(page)}`);
    await expect(trigger).toBeFocused();
    await expect(replacement).toHaveCSS("outline-style", "solid");
  }
});

test("the replacement can follow keyboard focus with only caller utilities", async ({ page }) => {
  await openPreview(page, { component: "fab" });
  const modes = axisTriggers(page, "focus");
  await expect(modes).toHaveCount(2);
  const replacement = page.locator("#publish .fab-main-action");
  for (const [i, width] of ["2px", "4px"].entries()) {
    await modes.nth(i).click();
    await modes.last().focus();
    await page.keyboard.press(tabKey(page));
    await expect(page.getByRole("button", { name: "Publishing actions" })).toBeFocused();
    await expect(replacement).toHaveCSS("outline-width", width);
    await expect(replacement).toHaveCSS("outline-offset", width);
  }
  await expect(replacement).not.toHaveClass(/outline-(offset-)?2\b/);
});

test("flower actions fan out within the frame and the decoration releases focus", async ({ page }) => {
  await openPreview(page, { component: "fab" });
  const modes = axisTriggers(page, "arrangement");
  await expect(modes).toHaveCount(2);
  const dial = page.locator("#zoom");
  const trigger = dial.getByRole("button", { name: "Zoom controls" });
  const close = dial.locator(":scope > .fab-close:nth-child(2)");
  for (const [i, display] of ["flex", "grid"].entries()) {
    await modes.nth(i).click();
    await expect(dial).toHaveCSS("display", display);
    await trigger.click();
    await expect(trigger).toHaveCSS("opacity", "0");
    const first = (await dial.getByRole("button", { name: "Zoom in" }).boundingBox())!;
    const last = (await dial.getByRole("button", { name: "Zoom out" }).boundingBox())!;
    expect(first.y).toBeGreaterThan(last.y);
    if (i === 0) expect(first.x).toBeCloseTo(last.x);
    else expect(first.x).toBeLessThan(last.x);
    const frame = (await dial.locator("..").boundingBox())!;
    expect(first.x).toBeGreaterThan(frame.x);
    expect(last.y).toBeGreaterThan(frame.y);
    await close.click();
    await expect(close).toBeHidden();
  }
});

test("a main action replaces close and reduced motion removes transitions", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await openPreview(page, { component: "fab" }, "running");
  const dial = page.locator("#publish");
  const main = dial.locator(":scope > .fab-main-action:nth-child(2)");
  await expect(dial.locator(".fab-close")).toHaveCount(0);
  await expect(main).not.toHaveCSS("transition-duration", "0s");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(main).toHaveCSS("transition-duration", "0s");
  await dial.getByRole("button", { name: "Publishing actions" }).click();
  await main.getByRole("button", { name: "Publish" }).click();
  await expect(example(page, "main_action").locator("output")).toHaveText("Published");
});
