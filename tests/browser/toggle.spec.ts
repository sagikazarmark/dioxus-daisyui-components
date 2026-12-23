import { expect, type Page, test } from "@playwright/test";

import { computedStyle, example, expectAxisGrows, expectAxisVaries, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "toggle" });
});

test.describe("styling", () => {
  // Both rows exercise the button axes with aria-pressed="true".
  test("every colour applies a colour of its own", async ({ page }) => {
    await expectAxisVaries(page, "color", "background-color");
  });

  test("every size applies a size of its own", async ({ page }) => {
    await expectAxisGrows(page, "size", "height");
  });

  test("a caller's classes join the component's own", async ({ page }) => {
    const toggle = page.locator("#caller-attributes");
    const classes = ((await toggle.getAttribute("class")) ?? "").split(/\s+/);

    expect(classes).toContain("btn");
    expect(classes).toContain("btn-primary");
    expect(classes).toContain("rounded-none");
    await expect(toggle).toHaveAttribute("aria-pressed", "true");

    // And the caller's applies, rather than merely surviving the merge, over a
    // corner radius daisyUI's own class sets, which the caller wins on cascade
    // layers rather than on specificity (ADR-0004).
    await expect(toggle).toHaveCSS("border-radius", "0px");
  });
});

test.describe("behaviour", () => {
  test("releasing control restores the initial or last user choice", async ({ page }) => {
    const panel = example(page, "ownership");
    const first = panel.getByText("First", { exact: true });
    const second = panel.getByText("Second", { exact: true });
    const check = async (firstPressed: boolean, secondPressed: boolean, changes: number) => {
      await expect(first).toHaveAttribute("aria-pressed", String(firstPressed));
      await expect(second).toHaveAttribute("aria-pressed", String(secondPressed));
      await expect(panel.locator("output")).toHaveText(`Changes: ${changes}`);
    };
    await check(true, false, 0);
    await panel.getByText("Force off").click();
    await check(false, false, 0);
    await panel.getByText("Use fallback").click();
    await check(true, false, 0);
    await second.click();
    await check(true, true, 1);
    await panel.getByText("Force on").click();
    await first.click();
    await check(false, true, 2);
    await panel.getByText("Force off").click();
    await check(false, false, 2);
    await panel.getByText("Use fallback").click();
    await check(false, true, 2);
  });

  const changes = (page: Page) => page.getByTestId("changes");
  const state = (page: Page) => page.getByTestId("state");

  test("aria-pressed changes the paint without a modifier class", async ({ page }) => {
    const released = page.locator("#released");
    const pressed = page.locator("#pressed");

    await expect(released).toHaveAttribute("aria-pressed", "false");
    await expect(pressed).toHaveAttribute("aria-pressed", "true");
    const classes = await released.getAttribute("class");
    expect(await pressed.getAttribute("class")).toBe(classes);

    const [releasedPaint, pressedPaint] = await computedStyle(
      page.locator("#released, #pressed"),
      "background-color",
    );
    expect(pressedPaint, "a pressed toggle paints like a released one").not.toBe(releasedPaint);

    // Compare at rest: daisyUI gives :focus-visible its own paint over both
    // the ARIA and forced-active looks. The keyboard ring must still show.
    await released.press("Space");
    await expect(released).toHaveAttribute("aria-pressed", "true");
    await expect(released).toHaveCSS("outline-style", "solid");
    await page.keyboard.press(tabKey(page));
    await expect(released).toHaveCSS("background-color", pressedPaint);
    expect(await released.getAttribute("class")).toBe(classes);
    await released.press("Space");
    await expect(released).toHaveAttribute("aria-pressed", "false");
    await page.keyboard.press(tabKey(page));
    await expect(released).toHaveCSS("background-color", releasedPaint);
  });

  test("a click and a keyboard press both flip the state", async ({ page }) => {
    const toggle = page.getByRole("button", { name: "Bold" });

    await expect(toggle).toHaveAttribute("aria-pressed", "false");

    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-pressed", "true");

    // The primitive focuses the button on click (Safari and Firefox on macOS
    // do not) so the keyboard is already on it by here.
    await expect(toggle).toBeFocused();

    await page.keyboard.press(" ");
    await expect(toggle).toHaveAttribute("aria-pressed", "false");

    await page.keyboard.press("Enter");
    await expect(toggle).toHaveAttribute("aria-pressed", "true");
  });

  test("a disabled toggle is announced disabled, takes no focus, and does not move", async ({
    page,
  }) => {
    const disabled = page.locator("#disabled");

    await expect(disabled).toBeDisabled();
    await expect(disabled).toHaveAttribute("aria-pressed", "false");

    // Tab from the toggle before it and focus lands past both disabled ones, so
    // they are passed over rather than merely refusing focus.
    await page.locator("#pressed").focus();
    await page.keyboard.press(tabKey(page));
    await expect(disabled).not.toBeFocused();
    await expect(page.locator("#disabled-pressed")).not.toBeFocused();

    await disabled.click({ force: true });
    await expect(disabled).toHaveAttribute("aria-pressed", "false");
  });

  test("a controlled toggle answers to its caller rather than to itself", async ({ page }) => {
    const toggle = page.locator("#controlled");
    const outside = page.locator("#release");

    await expect(state(page)).toHaveText("released");

    // Only the user interaction calls on_pressed_change.
    await toggle.click();
    await expect(state(page)).toHaveText("pressed");
    await expect(changes(page)).toHaveText("1");
    await expect(toggle).toHaveAttribute("aria-pressed", "true");

    // And a caller who never touched the toggle can release it, which is the
    // half an uncontrolled toggle cannot do.
    await outside.click();
    await expect(state(page)).toHaveText("released");
    await expect(toggle).toHaveAttribute("aria-pressed", "false");
    await expect(changes(page)).toHaveText("1");
  });
});
