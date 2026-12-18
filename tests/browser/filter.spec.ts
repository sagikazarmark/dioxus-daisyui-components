import { expect, test } from "@playwright/test";

import { example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "filter" });
});

test("the browser narrows the choices independently and clearing restores Tab entry", async ({ page }) => {
  const medium = page.getByRole("radiogroup", { name: "Medium" });
  const format = page.getByRole("radiogroup", { name: "Format" });
  await expect(medium).toHaveClass(/gap-y-2/);
  const clear = medium.locator("input.filter-reset");
  await expect(clear).toBeHidden();
  const ink = medium.getByRole("radio", { name: "Ink" });
  const oil = medium.getByRole("radio", { name: "Oil" });
  await expect(ink).toHaveClass(/btn-outline/);
  await expect(medium.getByRole("radio", { name: "Chalk" })).toBeDisabled();
  await ink.click();
  await expect(ink).toBeChecked();
  await expect(oil).toHaveCSS("opacity", "0");
  await expect(oil).toHaveCSS("width", "0px");
  await expect(clear).toBeVisible();
  await expect(clear).toHaveAccessibleName("Clear medium");
  expect(await clear.evaluate(el => getComputedStyle(el, "::after").content)).toContain("×");
  await expect(format.locator(":checked")).toHaveValue("small");
  expect(await ink.getAttribute("name")).not.toBe(await format.locator(":checked").getAttribute("name"));
  await clear.click();
  await expect(medium.locator(":checked")).toHaveCount(0);
  await expect(oil).toHaveCSS("opacity", "1");
  await example(page, "overview").focus();
  await page.keyboard.press(tabKey(page));
  await expect(ink).toBeFocused();
  await page.keyboard.press("Space");
  await expect(ink).toBeChecked();
  await expect(oil).toHaveCSS("opacity", "1");
  await page.keyboard.press("ArrowRight");
  await expect(oil).toBeChecked();
});

test("arrowing through choices and reset commits without leaving the Field", async ({ page }) => {
  const panel = example(page, "controlled");
  const group = panel.getByRole("radiogroup");
  const log = panel.locator("output");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await page.keyboard.press("Space");
  await expect(log).toHaveText("Edition: open · commits: 1 · exits: 0");
  await page.keyboard.press("ArrowRight");
  await expect(log).toHaveText("Edition: limited · commits: 2 · exits: 0");
  await page.keyboard.press("ArrowLeft");
  await expect(log).toHaveText("Edition: open · commits: 3 · exits: 0");
  await page.keyboard.press("ArrowLeft");
  // The disappearing reset hands focus back to the first enabled option.
  await expect(group.getByRole("radio", { name: "Open" })).toBeFocused();
  await expect(group.locator(":checked")).toHaveCount(0);
  await expect(log).toHaveText("Edition: · commits: 4 · exits: 0");
  await page.keyboard.press("ArrowRight");
  await expect(log).toHaveText("Edition: limited · commits: 5 · exits: 0");
  await page.keyboard.press("ArrowLeft");
  await expect(log).toHaveText("Edition: open · commits: 6 · exits: 0");
  await page.keyboard.press(tabKey(page));
  await expect(log).toHaveText("Edition: open · commits: 6 · exits: 1");
  await panel.getByRole("button", { name: "Set limited" }).click();
  await expect(group.locator(":checked")).toHaveValue("limited");
  await expect(log).toHaveText("Edition: limited · commits: 6 · exits: 1");
});

test("a dedicated native form synchronizes user and programmatic resets", async ({ page }) => {
  const panel = example(page, "reset");
  const form = panel.locator("form");
  const reset = form.getByRole("button", { name: "Clear scene" });
  await expect(reset).toHaveAttribute("type", "reset");
  await reset.click();
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
  await expect(form.locator(":checked")).toHaveCount(0);
  await form.getByRole("radio", { name: "City" }).click();
  await expect(panel.locator("output")).toHaveText("Scene: city · commits: 2");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 2");
  await expect(form.locator(":checked")).toHaveCount(0);
  await form.getByRole("radio", { name: "Lake" }).click();
  await expect(form.locator(":checked")).toHaveValue("lake");
});

test("a canceled reset click cannot commit a later scripted reset", async ({ page }) => {
  const panel = example(page, "reset");
  const form = panel.locator("form");
  await form.evaluate(el => el.addEventListener("click", event => event.preventDefault(), { once: true }));
  await form.getByRole("button", { name: "Clear scene" }).click();
  await expect(form.locator(":checked")).toHaveValue("lake");
  // Schedule a separate task after the cancelled native activation.
  await form.evaluate((el: HTMLFormElement) => setTimeout(() => el.reset(), 0));
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
});

test("required clearing is local and submission includes only successful controls", async ({ page }) => {
  const form = page.locator("#search-prints");
  await expect(form.locator("form")).toHaveCount(0);
  const valid = () => form.evaluate((el: HTMLFormElement) => el.checkValidity());
  const data = () => form.evaluate((el: HTMLFormElement) => [...new FormData(el)]);
  expect(await valid()).toBe(false);
  const shipping = form.getByRole("radiogroup", { name: "Shipping" });
  await expect(shipping.locator("input:disabled")).toHaveCount(3);
  await form.getByRole("textbox").fill("lake");
  await form.getByRole("radio", { name: "In stock" }).click();
  expect(await valid()).toBe(true);
  await form.getByRole("button", { name: "Clear availability" }).click();
  expect(await valid()).toBe(false);
  expect(await data()).toEqual([["q", "lake"]]);
  await form.getByRole("radio", { name: "Preorder" }).click();
  expect(await data()).toEqual([["q", "lake"], ["stock", "order"]]);
  await form.getByRole("button", { name: "Search prints" }).click();
  await expect(form.locator("output")).toHaveText("Submitted: order");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  expect(await data()).toEqual([["q", ""], ["stock", "order"]]);
});

test("Field metadata, focus requests and user writes reach the radio group", async ({ page }) => {
  const panel = example(page, "field");
  const group = panel.getByRole("radiogroup", { name: "Finish" });
  await expect(group).toHaveAccessibleDescription("Choose the paper surface.");
  await expect(group.locator('input[name="finish"]')).toHaveCount(3);
  await panel.getByRole("button").click();
  await expect(group.getByRole("radio", { name: "Matte" })).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(panel.locator("output")).toHaveText("Finish: gloss");
  await group.getByRole("radio", { name: "Clear finish" }).click();
  await expect(panel.locator("output")).toHaveText("Finish:");
  await panel.getByRole("button").click();
  await expect(group.getByRole("radio", { name: "Gloss" })).toBeFocused();
});
