import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "join" });
});

test("only the outside corners are rounded and adjacent borders overlap", async ({ page }) => {
  const groups = axis(page, "direction");
  expect(await computedStyle(groups, "flex-direction")).toEqual(["row", "column"]);
  for (const [i, group] of (await groups.all()).entries()) {
    const items = group.locator(":scope > button");
    const corners = await items.evaluateAll((nodes) => nodes.map((node) => {
      const s = getComputedStyle(node);
      return [s.borderTopLeftRadius, s.borderTopRightRadius, s.borderBottomRightRadius,
        s.borderBottomLeftRadius].map((r) => parseFloat(r) > 0);
    }));
    expect(corners).toEqual([
      [true, i === 1, false, i === 0],
      [false, false, false, false],
      [false, i === 0, true, i === 1],
    ]);
    const margins = await computedStyle(items, i ? "margin-top" : "margin-left");
    const border = parseFloat((await computedStyle(items, "border-top-width"))[0]);
    expect(border).toBeGreaterThan(0);
    expect(margins.map(parseFloat)).toEqual([0, -border, -border]);
  }
});

test("a wrapped input inherits the first corner and keeps native form and focus order", async ({ page }) => {
  const search = page.locator("#joined-search");
  const input = search.getByRole("textbox", { name: "Query" });
  await expect(input).not.toHaveCSS("border-top-left-radius", "0px");
  await expect(input).toHaveCSS("border-top-right-radius", "0px");
  await example(page, "search").focus();
  await page.keyboard.press(tabKey(page));
  await expect(input).toBeFocused();
  await input.fill("report");
  await page.keyboard.press(tabKey(page));
  await expect(search.getByRole("combobox")).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await expect(search.getByRole("button")).toBeFocused();
  expect(await search.evaluate((el) => Object.fromEntries(new FormData(el.closest("form")!))))
    .toEqual({ q: "report", scope: "All" });
});

test("caller classes change direction at the breakpoint", async ({ page }) => {
  const join = page.locator("#responsive-join");
  await expect(join).toHaveAttribute("data-owner", "caller");
  await expect(join).toHaveCSS("flex-direction", "row");
  await page.setViewportSize({ width: 800, height: 800 });
  await expect(join).toHaveCSS("flex-direction", "column");
});
