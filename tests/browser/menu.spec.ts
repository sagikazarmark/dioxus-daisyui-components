import { expect, test } from "@playwright/test";

import { axis, computedStyle, example, expectGrows, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  // Closed details can suspend transitions indefinitely in Firefox and WebKit.
  await openPreview(page, { component: "menu" }, "running");
});

test("the navigation stays a list, with active paint on the current anchor", async ({ page }) => {
  const nav = page.getByRole("navigation", { name: "Workspace" });
  const list = nav.getByRole("list");
  await expect(list).toHaveClass(/\brounded-box\b/);
  await expect(list.locator(":scope > li")).toHaveCount(4);
  await expect(list.locator(":scope > li.menu-title")).toHaveText("Projects");
  await expect(list.locator(":scope > li.menu-title")).toHaveCSS("font-weight", "600");
  await expect(nav.getByRole("menuitem")).toHaveCount(0);
  const current = list.getByRole("link", { name: "Overview" });
  await expect(current).toHaveAttribute("aria-current", "page");
  const other = list.getByRole("link", { name: "Components New" });
  await expect(other.locator("svg")).toHaveAttribute("aria-hidden", "true");
  await expect(other.locator(":scope > .badge")).toHaveCSS("justify-self", "flex-end");
  expect((await computedStyle(current, "background-color"))[0])
    .not.toEqual((await computedStyle(other, "background-color"))[0]);
  await expect(page.locator("#nested-menu > li > ul > li > a")).toHaveCount(2);
});

test("Tab skips the disabled action and follows ordinary links", async ({ page }) => {
  const menu = page.locator("#workspace");
  const archive = menu.getByRole("button");
  await expect(archive).toBeDisabled();
  await expect(archive).toHaveCSS("pointer-events", "none");
  await example(page, "overview").focus();
  await page.keyboard.press(tabKey(page));
  await expect(menu.getByRole("link").first()).toBeFocused();
  await page.keyboard.press(tabKey(page));
  await expect(menu.getByRole("link").last()).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/components$/);
});

test("direction lays out the list and size reaches direct actions", async ({ page }) => {
  expect(await computedStyle(axis(page, "direction"), "flex-direction")).toEqual(["column", "row"]);
  const links = axis(page, "size").getByRole("link");
  await expect(links).toHaveCount(5);
  expectGrows((await computedStyle(links, "font-size")).map(parseFloat), "menu size");
});

test("the native summary opens and returns; only paged mode hides its siblings", async ({ page }) => {
  const menus = axis(page, "layout");
  await expect(menus).toHaveCount(2);
  for (const [index, menu] of (await menus.all()).entries()) {
    const summary = menu.locator("li > details > summary");
    const branch = menu.locator("details > ul");
    const home = menu.getByRole("link", { name: "Home" });
    await expect(branch).toBeHidden();
    await summary.focus();
    await page.keyboard.press("Enter");
    await expect(menu.locator("details")).toHaveJSProperty("open", true);
    await expect(branch).toBeVisible();
    if (index === 1) {
      await expect(home).toBeHidden();
      expect((await computedStyle(summary, "content", "::before"))[0]).toContain("Back");
    } else {
      await expect(home).toBeVisible();
      // The list has its full layout height even while ::details-content
      // clips it to zero. WebKit skips the links until the disclosure expands.
      await expect.poll(() => branch.evaluate(list =>
        list.parentElement!.getBoundingClientRect().bottom >= list.getBoundingClientRect().bottom,
      )).toBe(true);
    }
    await page.keyboard.press(tabKey(page));
    await expect(branch.getByRole("link").first()).toBeFocused();
    await page.keyboard.press(`Shift+${tabKey(page)}`);
    await page.keyboard.press("Space");
    await expect(branch).toBeHidden();
    await expect(home).toBeVisible();
  }
});
