import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, expectAxisVaries, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "link" });
});

test("the inherited colour and eight theme colours apply independently of underline", async ({ page }) => {
  await expect(axis(page, "color")).toHaveCount(9);
  await expectAxisVaries(page, "color", "color");
  const links = axis(page, "underline");
  expect(await computedStyle(links, "text-decoration-line")).toEqual(["underline", "none"]);
  await links.last().hover();
  await expect(links.last()).toHaveCSS("text-decoration-line", "underline");
});

test("the anchor takes keyboard focus and Enter follows its href", async ({ page }) => {
  const panel = example(page, "overview");
  const link = panel.getByRole("link", { name: "installation guide" });
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(link).toBeFocused();
  await expect(link).toHaveCSS("outline-style", "solid");
  await expect(link).toHaveCSS("text-decoration-line", "underline");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/docs\/installation$/);
});

test("external and download attributes stay on the styled anchor", async ({ page }) => {
  const external = page.locator("a.link#external-link");
  await expect(external).toHaveAccessibleName("daisyUI");
  await expect(external).toHaveAttribute("href", "https://daisyui.com/");
  await expect(external).toHaveAttribute("target", "_blank");
  await expect(external).toHaveAttribute("rel", "noopener noreferrer");
  await expect(external).toHaveCSS("font-weight", "700");
  await expect(page.getByRole("link", { name: "Download note" })).toHaveAttribute("download", "hello.txt");
});
