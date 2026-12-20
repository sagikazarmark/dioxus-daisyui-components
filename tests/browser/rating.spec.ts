import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, expectGrows, expectVaries, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "rating" });
});

test("the selected score fills exactly the preceding masks, by pointer and keyboard", async ({ page }) => {
  const group = page.getByRole("radiogroup", { name: "Service" });
  const radios = group.getByRole("radio");
  await expect(group.locator(':scope > input[type="radio"]')).toHaveCount(5);
  const fill = async () => (await computedStyle(radios, "opacity")).map(Number);
  await expect(group.getByRole("radio", { name: "3 of 5" })).toBeChecked();
  expect(await fill()).toEqual([1, 1, 1, 0.2, 0.2]);
  await radios.nth(1).click();
  await expect(radios.nth(1)).toBeChecked();
  expect(await fill()).toEqual([1, 1, 0.2, 0.2, 0.2]);
  await radios.nth(1).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(radios.first()).toBeFocused();
  await expect(radios.first()).toBeChecked();
  expect(await fill()).toEqual([1, 0.2, 0.2, 0.2, 0.2]);
});

test("sizes grow, shapes differ, and unnamed groups remain independent", async ({ page }) => {
  const groups = axis(page, "size");
  const first = groups.locator("input:first-child");
  await expect(first).toHaveCount(5);
  expectGrows((await computedStyle(first, "height")).map(parseFloat), "size");
  const names = await first.evaluateAll((inputs) => inputs.map((input) => (input as HTMLInputElement).name));
  expectVaries(names, "radio group names");
  await first.first().click();
  await expect(groups.locator(":checked")).toHaveCount(5);
  await expect(groups.last().getByRole("radio", { name: "4 of 5" })).toBeChecked();
  const shapes = axis(page, "shape").locator("input:first-child");
  const masks = await computedStyle(shapes, "mask-image");
  expect(masks).toHaveLength(4);
  expect(masks).not.toContain("none");
  expectVaries(masks, "shape");
  const defaultFill = (await computedStyle(first, "background-color"))[0];
  await expect(shapes.first()).not.toHaveCSS("background-color", defaultFill);
});

test("each half has a distinct target, accessible name and fill", async ({ page }) => {
  const groups = axis(page, "precision");
  const whole = groups.first().getByRole("radio");
  const half = groups.last().getByRole("radio");
  await expect(whole).toHaveCount(3);
  await expect(half).toHaveCount(6);
  await expect(half.nth(4)).toBeChecked();
  const width = parseFloat((await computedStyle(whole, "width"))[0]);
  expect(parseFloat((await computedStyle(half, "width"))[0])).toBe(width / 2);
  expect((await computedStyle(half, "mask-position")).map(parseFloat)).toEqual([0, 100, 0, 100, 0, 100]);
  await groups.last().getByRole("radio", { name: "1.5 of 3" }).click();
  await expect(half.nth(2)).toBeChecked();
  expect((await computedStyle(half, "opacity")).map(Number)).toEqual([1, 1, 1, 0.2, 0.2, 0.2]);
  await half.nth(3).click();
  await expect(half.nth(3)).toBeChecked();
});

test("a change commits once, arrowing stays inside, clearing and external writes agree", async ({ page }) => {
  const review = page.getByRole("radiogroup", { name: "Review", exact: true });
  const log = page.locator("#review-log");
  await review.locator(":checked").focus();
  await page.keyboard.press("ArrowRight");
  await expect(log).toHaveText("Rating: 3 · commits: 1 · exits: 0");
  await page.keyboard.press(tabKey(page));
  await expect(log).toHaveText("Rating: 3 · commits: 1 · exits: 1");
  const clear = review.getByRole("radio", { name: "Clear review" });
  await clear.click();
  await expect(clear).toBeChecked();
  await expect(log).toContainText("Rating: · commits: 2");
  expect((await computedStyle(review.locator(".mask"), "opacity")).map(Number))
    .toEqual([0.2, 0.2, 0.2, 0.2, 0.2]);
  await page.getByRole("button", { name: "Set maximum" }).click();
  await expect(review.getByRole("radio", { name: "5 of 5" })).toBeChecked();
  await expect(log).toContainText("Rating: 5 · commits: 2");
});

test("required radios validate and submit; disabled radios are inert and omitted", async ({ page }) => {
  const form = page.locator("#rating-form");
  const valid = () => form.evaluate((el: HTMLFormElement) => el.checkValidity());
  expect(await valid()).toBe(false);
  const previous = form.getByRole("radiogroup", { name: "Previous score" });
  await expect(previous.getByRole("radio").first()).toBeDisabled();
  await previous.getByRole("radio").first().click({ force: true });
  await expect(previous.getByRole("radio").nth(3)).toBeChecked();
  await form.getByRole("radiogroup", { name: "Quality" }).getByRole("radio").nth(1).click();
  expect(await valid()).toBe(true);
  expect(await form.evaluate((el: HTMLFormElement) => [...new FormData(el)])).toEqual([["quality", "2"]]);
  await form.getByRole("button").click();
  await expect(example(page, "form").locator("output")).toHaveText("Submitted: 2");
  expect(await form.evaluate((el: HTMLFormElement) => {
    el.reset();
    return [...new FormData(el)];
  })).toEqual([["quality", "2"]]);
  await expect(previous.getByRole("radio").nth(3)).toBeChecked();
  expect(await valid()).toBe(true);
});

test("Field metadata, focus requests and user writes reach the native group", async ({ page }) => {
  const panel = example(page, "field");
  const group = panel.getByRole("radiogroup", { name: "Book score" });
  await expect(group).toHaveAccessibleDescription("Choose a score from one to five.");
  await expect(group).toHaveAttribute("aria-required", "true");
  await expect(group.locator('input[name="book"]:required')).toHaveCount(5);
  await panel.getByRole("button").click();
  await expect(group.getByRole("radio").nth(1)).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(panel.locator("output")).toHaveText("Book: 3");
  await panel.locator("form").evaluate((form: HTMLFormElement) => form.reset());
  await expect(group.getByRole("radio").nth(2)).toBeChecked();
  await expect(panel.locator("output")).toHaveText("Book: 3");
});

test("a controlled score survives rejected choices, clearing and native reset", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const radios = form.getByRole("radio");
  const check = async (value: string, commits: number) => {
    await expect(page.locator("#review-log")).toContainText(`Rating: ${value} · commits: ${commits}`);
    await expect(form.getByRole("radio", { checked: true })).toHaveValue(value);
    expect(await form.evaluate((node: HTMLFormElement) => [...new FormData(node)]))
      .toEqual([["review", value]]);
    expect((await computedStyle(form.locator(".mask"), "opacity")).map(Number))
      .toEqual([1, 2, 3, 4, 5].map(n => n <= Number(value) ? 1 : 0.2));
  };
  await radios.nth(3).click();
  await check("3", 1);
  const lock = form.getByRole("button", { name: "Lock score" });
  await lock.click();
  for (const [i, index] of [4, 4, 0].entries()) {
    await radios.nth(index).click();
    await check("3", i + 2);
  }
  await form.getByText("Set maximum").click();
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await check("5", 4);
  await lock.click();
  await radios.first().click();
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await check("", 5);
});
