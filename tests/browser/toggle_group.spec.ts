import { expect, type Locator, type Page, test } from "@playwright/test";

import { computedStyle, example, expectAxisGrows, expectAxisVaries, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "toggle_group" });
});

test.describe("styling", () => {
  test("every colour applies a colour of its own", async ({ page }) => {
    await expectAxisVaries(page, "color", "background-color");
  });

  test("every size applies a size of its own", async ({ page }) => {
    await expectAxisGrows(page, "size", "height");
  });

  // What `join` buys, and the reason the items have to be its direct children:
  // daisyUI rounds the ends of the row and squares everything between them,
  // through `:scope > :first-child` and `:scope > :last-child`. An item inside
  // a wrapper would leave every corner rounded, which is what this would catch.
  test("a joined row is rounded at its ends and square between them", async ({ page }) => {
    const items = page.locator("#group-horizontal > *");
    await expect(items).toHaveCount(3);

    const [first, middle, last] = await items.evaluateAll((nodes) =>
      nodes.map((node) => {
        const style = getComputedStyle(node);
        return {
          start: parseFloat(style.borderStartStartRadius),
          end: parseFloat(style.borderEndEndRadius),
        };
      }),
    );

    expect(first.start, "the first item is not rounded at the start of the row").toBeGreaterThan(0);
    expect(last.end, "the last item is not rounded at the end of the row").toBeGreaterThan(0);
    expect(middle.start, "an item in the middle of the row is rounded").toBe(0);
    expect(middle.end, "an item in the middle of the row is rounded").toBe(0);
  });

  test("a caller's classes join the component's own", async ({ page }) => {
    const item = page.locator("#caller-attributes");
    const classes = ((await item.getAttribute("class")) ?? "").split(/\s+/);

    expect(classes).toContain("join-item");
    expect(classes).toContain("btn");
    expect(classes).toContain("btn-primary");
    expect(classes).toContain("rounded-s-none");
    await expect(item).toHaveAttribute("aria-pressed", "true");

    // And the caller's applies, rather than merely surviving the merge, over
    // the radius daisyUI's own join put on the first item of the row, which the
    // caller wins on cascade layers rather than on specificity (ADR-0004).
    await expect(item).toHaveCSS("border-start-start-radius", "0px");

    // The group takes a caller's classes the same way.
    expect(((await page.locator("#caller-group").getAttribute("class")) ?? "").split(/\s+/))
      .toEqual(expect.arrayContaining(["join", "join-horizontal", "w-64"]));
  });
});

test.describe("behaviour", () => {
  test("single and multiple mode retain user sets across control changes", async ({ page }) => {
    const panel = example(page, "ownership");
    const items = panel.locator("button[aria-pressed]");
    const check = async (states: boolean[], changes: number) => {
      await expect.poll(() => items.evaluateAll(nodes => nodes.map(n => n.getAttribute("aria-pressed"))))
        .toEqual(states.map(String));
      await expect(panel.locator("output")).toHaveText(`Changes: ${changes}`);
    };
    await check([true, false, false, true], 0);
    await panel.getByText("Force second").click();
    await check([false, true, false, true], 0);
    await panel.getByText("Use fallback").click();
    await check([true, false, false, true], 0);
    await items.nth(2).click();
    await check([true, false, true, true], 1);
    await panel.getByText("Force first").click();
    await items.nth(1).click();
    await check([false, true, true, false], 2);
    await panel.getByText("Force first").click();
    await check([true, false, true, false], 2);
    await panel.getByText("Use fallback").click();
    await check([false, true, true, true], 2);
  });

  test("multiple items paint independently from aria-pressed", async ({ page }) => {
    const off = item(page, "Off");
    const on = item(page, "On");

    await expect(off).toHaveAttribute("aria-pressed", "false");
    await expect(on).toHaveAttribute("aria-pressed", "true");
    const classes = await off.getAttribute("class");
    expect(await on.getAttribute("class")).toBe(classes);

    const [offPaint, onPaint] = await computedStyle(
      page.locator("#group-states > *"),
      "background-color",
    );
    expect(onPaint, "a pressed item paints the same as an unpressed one").not.toBe(offPaint);

    await off.click();
    await page.mouse.move(0, 0);
    await expect(off).toHaveAttribute("aria-pressed", "true");
    await expect(on).toHaveAttribute("aria-pressed", "true");
    await expect(off).toHaveCSS("background-color", onPaint);
    expect(await off.getAttribute("class")).toBe(classes);

    await on.press("Space");
    await expect(on).toHaveAttribute("aria-pressed", "false");
    await expect(on).toHaveCSS("background-color", offPaint);
    await expect(off).toHaveAttribute("aria-pressed", "true");
    await expect(off).toHaveCSS("background-color", onPaint);
  });

  test("the group is one tab stop and the arrow keys move inside it", async ({ page }) => {
    const group = page.locator("#group-horizontal");
    const items = group.locator("> *");

    // Focus is arrived at by tabbing off the panel this example is rendered
    // in, rather than set outright: a `focus()` on the item would make any
    // assertion about the focus order say nothing.
    await example(page, "orientation").focus();
    await page.keyboard.press(tabKey(page));
    await expect(items.nth(0)).toBeFocused();

    await page.keyboard.press("ArrowRight");
    await expect(items.nth(1)).toBeFocused();

    // Right and left move through a row; up and down are the column's, and the
    // group is horizontal here, so they are left alone.
    await page.keyboard.press("ArrowDown");
    await expect(items.nth(1)).toBeFocused();

    await page.keyboard.press("End");
    await expect(items.nth(2)).toBeFocused();

    // One tab stop: tabbing again leaves the group rather than walking through
    // the rest of it.
    await page.keyboard.press(tabKey(page));
    await expect(items.nth(0)).not.toBeFocused();
    await expect(items.nth(1)).not.toBeFocused();
    await expect(items.nth(2)).not.toBeFocused();
  });

  test("a column moves on the up and down arrows instead", async ({ page }) => {
    const items = page.locator("#group-vertical > *");

    await items.nth(0).focus();
    await page.keyboard.press("ArrowDown");
    await expect(items.nth(1)).toBeFocused();

    await page.keyboard.press("ArrowUp");
    await expect(items.nth(0)).toBeFocused();

    // And it is laid out the way it is navigated, which is what the emitted
    // orientation class is for: an unclassed `.join` is a row whatever the
    // keyboard does.
    const [first, second] = await items.evaluateAll((nodes) =>
      nodes.map((node) => node.getBoundingClientRect()),
    );
    expect(second.top, "a vertical group laid itself out as a row").toBeGreaterThanOrEqual(
      first.bottom - 1,
    );
  });

  test("an uncontrolled single selection starts from the default set", async ({ page }) => {
    const week = item(page, "Week");
    const day = item(page, "Day");
    await expect(week).toHaveAttribute("aria-pressed", "true");
    await expect(day).toHaveAttribute("aria-pressed", "false");
    await day.press("Enter");
    await expect(week).toHaveAttribute("aria-pressed", "false");
    await expect(day).toHaveAttribute("aria-pressed", "true");
    await day.press("Space");
    await expect(day).toHaveAttribute("aria-pressed", "false");
  });

  test("a controlled group that allows one at a time releases the last", async ({ page }) => {
    const pressed = page.getByTestId("pressed");
    const grid = item(page, "Grid");
    const list = item(page, "List");

    await expect(pressed).toHaveText("nothing");
    const [releasedPaint] = await computedStyle(grid, "background-color");

    await grid.click();
    await page.mouse.move(0, 0);
    await expect(pressed).toHaveText("0");
    await expect(grid).toHaveAttribute("aria-pressed", "true");
    const [pressedPaint] = await computedStyle(grid, "background-color");
    expect(pressedPaint).not.toBe(releasedPaint);

    // The caller's set, both announcements and both fills change together.
    await list.click();
    await page.mouse.move(0, 0);
    await expect(pressed).toHaveText("1");
    await expect(list).toHaveAttribute("aria-pressed", "true");
    await expect(grid).toHaveAttribute("aria-pressed", "false");
    await expect(grid).toHaveCSS("background-color", releasedPaint);
    await expect(list).toHaveCSS("background-color", pressedPaint);
  });

  test("a disabled item is announced disabled, takes no focus, and does not press", async ({
    page,
  }) => {
    const disabled = item(page, "Disabled");

    await expect(disabled).toBeDisabled();
    await expect(disabled).toHaveAttribute("aria-pressed", "false");

    // The roving focus passes over it rather than landing on something inert.
    await item(page, "Off").focus();
    await page.keyboard.press("ArrowRight");
    await expect(item(page, "On")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(disabled).not.toBeFocused();

    await disabled.click({ force: true });
    await expect(disabled).toHaveAttribute("aria-pressed", "false");
  });
});

/** One of the items the page renders, by the name it is announced under. */
function item(page: Page, name: string): Locator {
  return page.getByRole("button", { name, exact: true });
}
