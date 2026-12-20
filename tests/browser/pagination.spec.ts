import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, expectGrows, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "pagination", theme: "dark" });
});

test("page links announce and paint the current page; the gap is not a control", async ({ page }) => {
  const pages = page.getByRole("navigation", { name: "Navigation guide" });
  const current = pages.getByRole("link", { name: "Page 2" });
  await expect(current).toHaveAttribute("aria-current", "page");
  await expect(pages.locator('[aria-current="page"]')).toHaveCount(1);
  const colors = await computedStyle(pages.getByRole("link"), "background-color");
  expect(colors[2]).not.toEqual(colors[1]);
  await expect(pages.getByText("…")).toHaveJSProperty("tabIndex", -1);
  await current.focus();
  await page.keyboard.press(tabKey(page));
  await expect(pages.getByRole("link", { name: "Page 8" })).toBeFocused();
  await expect(pages.locator('a[rel="prev"]')).toHaveAttribute("href", "/components/link?theme=dark");
  await expect(current).toHaveAttribute("href", new URL(page.url()).pathname + "?theme=dark");
  await page.keyboard.press(tabKey(page));
  await expect(pages.getByRole("link", { name: "Next" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.locator('[data-page="menu"]')).toBeAttached();
  await expect(page).toHaveURL(/\/components\/menu\?theme=dark$/);
  await expect(page.locator('[data-switcher="theme"] [data-value="dark"]')).toBeChecked();
  await page.goBack();
  await expect(current).toHaveAttribute("aria-current", "page");
  await expect(page).toHaveURL(/\/components\/pagination\?theme=dark$/);
});

test("selection is caller-controlled and boundary buttons really disable", async ({ page }) => {
  const pages = page.getByRole("navigation", { name: "Gallery" });
  await expect(pages).toHaveAttribute("data-owner", "caller");
  await expect(pages).toHaveClass(/\bshadow-sm\b/);
  const previous = pages.getByRole("button", { name: "Previous" });
  const next = pages.getByRole("button", { name: "Next" });
  const current = pages.locator('[aria-current="page"]');
  await expect(previous).toBeDisabled();
  await example(page, "selection").focus();
  await page.keyboard.press(tabKey(page));
  await expect(current).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await page.keyboard.press("Space");
  await expect(current).toHaveAccessibleName("Page 2");
  await next.click();
  await expect(current).toHaveAccessibleName("Page 3");
  await expect(next).toBeDisabled();
  await next.click({ force: true });
  await expect(current).toHaveAccessibleName("Page 3");
  await previous.click();
  await expect(current).toHaveAccessibleName("Page 2");
});

test("size applies to the buttons; only the outer corners are rounded", async ({ page }) => {
  const controls = axis(page, "size").locator(":scope > a:first-child");
  await expect(controls).toHaveCount(5);
  await expect(controls.first()).toHaveAccessibleName("1: Guide");
  await expect(axis(page, "size").first().getByRole("link").last()).toHaveAccessibleName("2: Gallery");
  expectGrows((await computedStyle(controls, "height")).map(parseFloat), "size");
  const directions = axis(page, "direction");
  expect(await computedStyle(directions, "flex-direction")).toEqual(["row", "column"]);
  for (const [index, nav] of (await directions.all()).entries()) {
    const first = nav.locator("a").first();
    await expect(first).not.toHaveCSS("border-top-left-radius", "0px");
    await expect(first).toHaveCSS(index ? "border-bottom-left-radius" : "border-top-right-radius", "0px");
    const last = nav.locator("a").last();
    await expect(last).not.toHaveCSS("border-bottom-right-radius", "0px");
    expect(parseFloat((await computedStyle(last, index ? "margin-top" : "margin-left"))[0]))
      .toBeLessThan(0);
  }
});
