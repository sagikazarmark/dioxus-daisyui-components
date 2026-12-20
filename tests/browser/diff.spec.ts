import { expect, type Locator, test } from "@playwright/test";

import { axis, example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "diff" });
});

function split(figure: Locator) {
  return figure.evaluate((node) =>
    node.firstElementChild!.getBoundingClientRect().width / node.getBoundingClientRect().width,
  );
}

test("ordered layers share a half-width track and retain their real content", async ({ page }) => {
  const figure = page.getByRole("figure", { name: "Lake study, before and after sunset" });
  await expect(figure).toHaveClass(/aspect-video/);
  const handle = figure.locator(":scope > .diff-item-1:first-child + .diff-item-2 + .diff-resizer:last-child");
  await expect(handle).toHaveCSS("resize", "horizontal");
  await expect(handle).toHaveCSS("overflow", "hidden");
  await expect(figure.locator(".diff-item-2")).toHaveAttribute("title", "Night edition");
  expect(await split(figure)).toBeCloseTo(0.5);
  await expect(figure.getByRole("img")).toHaveCount(2);
  const text = page.getByRole("figure", { name: "Poster typography" });
  await expect(text.getByRole("img")).toHaveCount(0);
  await expect(text.locator("p")).toHaveCount(2);
});

test("two keyboard stops reveal opposite sides", async ({ page }) => {
  const figure = page.locator("#editions");
  await example(page, "overview").focus();
  await page.keyboard.press(tabKey(page));
  await expect(figure).toBeFocused();
  await expect.poll(() => split(figure)).toBeCloseTo(0.95);
  await page.keyboard.press(tabKey(page));
  await expect(figure.getByRole("group", { name: "Reveal the night edition" })).toBeFocused();
  await expect.poll(() => split(figure)).toBeCloseTo(0.05);
});

test("the caller can replace the handle gutter without replacing the resizer", async ({ page }) => {
  const handles = axis(page, "resizer").locator(".diff-resizer");
  await expect(handles).toHaveCount(2);
  await expect(handles.first()).toHaveCSS("overflow-y", "hidden");
  await expect(handles.last()).toHaveCSS("overflow-y", "scroll");
  await expect(handles.last()).not.toHaveClass(/hover:overflow-y-scroll|:w-3\b/);
  await expect(handles.last()).toHaveCSS("resize", "horizontal");
});

test("dragging the native resize corner moves the dividing line", async ({ page }) => {
  const figure = page.locator("#editions");
  await figure.scrollIntoViewIfNeeded();
  const box = (await figure.locator(".diff-resizer").boundingBox())!;
  const x = box.x + box.width - 5;
  const y = box.y + box.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 60, y, { steps: 6 });
  await page.mouse.up();
  await expect.poll(() => split(figure)).toBeGreaterThan(0.55);
});
