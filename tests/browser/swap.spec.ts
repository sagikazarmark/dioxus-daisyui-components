import { expect, test, type Locator } from "@playwright/test";

import { axis, computedStyle, decorativeAxis, example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "swap" });
});

const transitions = ["Default", "Rotate", "Flip"];

async function expectFace(label: Locator, name: string, face: string, checked: boolean, mixed = false) {
  const input = label.getByRole("checkbox");
  await expect(input).toHaveAccessibleName(name);
  await expect(input).toHaveJSProperty("checked", checked);
  await expect(input).toHaveJSProperty("defaultChecked", checked);
  await expect(input).toHaveJSProperty("indeterminate", mixed);
  const state = mixed ? " [checked=mixed]" : checked ? " [checked]" : "";
  const disabled = await input.isDisabled() ? " [disabled]" : "";
  expect(await input.ariaSnapshot()).toBe(`- checkbox "${name}"${state}${disabled}`);
  // Flip keeps the outgoing face opaque, but turns its hidden back towards us.
  await expect.poll(() => label.locator("span").evaluateAll(faces => faces.flatMap(face => {
    const style = getComputedStyle(face);
    const matrix = new DOMMatrix(style.transform === "none" ? undefined : style.transform);
    if (style.opacity === "0" || (matrix.m33 < 0 && style.backfaceVisibility === "hidden")) return [];
    return [[face.textContent, Number(style.opacity), matrix.m11, matrix.m22, matrix.m33, parseFloat(style.rotate) || 0]];
  }))).toEqual([[face, 1, 1, 1, 1, 0]]);
}

test("the label and keyboard toggle one checkbox with a stable accessible name", async ({ page }) => {
  const panel = example(page, "overview");
  const label = panel.locator("label.swap#notifications");
  const input = label.getByRole("checkbox", { name: "Notifications", exact: true });
  await expect(label).toHaveClass(/\bfont-semibold\b/);
  await expect(input).toHaveClass(/\bpeer\b/);
  await expect(input).toHaveAttribute("name", "notifications");
  await expect(label.locator("span[aria-hidden=true]")).toHaveCount(2);
  await expect(label.locator(".swap-on")).toHaveCSS("opacity", "0");
  await expect(label.locator(".swap-off")).toHaveCSS("opacity", "1");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(input).toBeFocused();
  await page.keyboard.press("Space");
  await expect(input).toBeChecked();
  await expect(label.locator(".swap-on")).toHaveCSS("opacity", "1");
  await expect(label.locator(".swap-off")).toHaveCSS("opacity", "0");
  await label.click();
  await expect(input).not.toBeChecked();
});

test("fade, rotation and flip apply different transforms to the faces", async ({ page }) => {
  const swaps = axis(page, "transition");
  await expect(swaps).toHaveCount(3);
  const plain = swaps.first().locator(".swap-on");
  await expect(plain).toHaveCSS("rotate", "none");
  await expect(plain).toHaveCSS("transform", "none");
  const rotate = swaps.nth(1);
  await expect(rotate.locator(".swap-on")).toHaveCSS("rotate", "45deg");
  await rotate.click();
  await expect(rotate.locator(".swap-off")).toHaveCSS("rotate", "-45deg");
  const flip = swaps.last();
  await expect(flip).toHaveCSS("transform-style", "preserve-3d");
  await expect(flip.locator(".swap-on")).toHaveCSS("backface-visibility", "hidden");
  // Both back faces are hidden. The rotation determines which front faces the reader.
  const facing = () => flip.locator("span").evaluateAll((faces) =>
    faces.map((face) => {
      const transform = getComputedStyle(face).transform;
      return transform === "none" ? 1 : new DOMMatrix(transform).m11;
    }));
  expect(await facing()).toEqual([-1, 1]);
  await flip.click();
  await expect(flip.locator(".swap-off")).toHaveCSS("backface-visibility", "hidden");
  await expect(flip.locator(".swap-on")).toHaveCSS("opacity", "1");
  expect(await facing()).toEqual([1, -1]);
});

test("external activation only changes the decorative display", async ({ page }) => {
  const displays = decorativeAxis(page, "active");
  await expect(displays).toHaveCount(2);
  for (const display of await displays.all()) {
    await expect(display).toHaveClass(/\bswap\b/);
    await expect(display).toHaveAttribute("aria-hidden", "true");
    await expect(display.locator("input")).toHaveCount(0);
  }
  expect(await computedStyle(displays.locator(".swap-on"), "opacity")).toEqual(["0", "1"]);
  expect(await computedStyle(displays.locator(".swap-off"), "opacity")).toEqual(["1", "0"]);
  const button = page.getByRole("button", { name: "Playback", exact: true });
  await expect(button.locator("input")).toHaveCount(0);
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "0");
  await button.click();
  await expect(button).toHaveAttribute("aria-pressed", "true");
  await expect(button.locator(".swap-on")).toHaveCSS("opacity", "1");
  await expect(button.locator(".swap-off")).toHaveCSS("opacity", "0");
  await button.press("Space");
  await expect(button).toHaveAttribute("aria-pressed", "false");
  await expect(button.locator(".swap-off")).toHaveCSS("opacity", "1");
});

test("the controlled checkbox submits its form value and follows external writes", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const entries = () => form.evaluate((node: HTMLFormElement) => [...new FormData(node)]);
  const checkbox = form.getByRole("checkbox", { name: "Weekly digest" });
  expect(await entries()).toEqual([]);
  await form.locator("label").click();
  await expect(checkbox).toBeChecked();
  expect(await entries()).toEqual([["digest", "weekly"]]);
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await expect(checkbox).toBeChecked();
  expect(await entries()).toEqual([["digest", "weekly"]]);
  await form.getByRole("button", { name: "Unsubscribe" }).click();
  await form.evaluate((node: HTMLFormElement) => node.reset());
  await expect(checkbox).not.toBeChecked();
  await expect(form.locator(".swap-off")).toHaveCSS("opacity", "1");
  expect(await entries()).toEqual([]);
});

test("rejected changes restore both faces and submission without extra commits", async ({ page }) => {
  const form = example(page, "controlled").locator("form");
  const lock = form.getByRole("button", { name: "Lock subscription" });
  const input = form.getByRole("checkbox", { name: "Weekly digest" });
  await lock.click();
  for (const [i, checked] of [false, false, true, true].entries()) {
    if (i >= 2) await lock.click();
    if (i % 2) await input.press("Space");
    else await form.locator("label").click();
    await expect(example(page, "controlled").locator("output")).toHaveText(`Subscribed: ${checked} · commits: ${i + 1}`);
    await expect(input).toBeChecked({ checked });
    await expect(form.locator(checked ? ".swap-on" : ".swap-off")).toHaveCSS("opacity", "1");
    expect(await form.evaluate((el: HTMLFormElement) => [...new FormData(el)]))
      .toEqual(checked ? [["digest", "weekly"]] : []);
  }
});

test("a disabled input cannot toggle; mixed is a native initial property", async ({ page }) => {
  const panel = example(page, "states");
  const locked = panel.getByRole("checkbox", { name: "Locked Default" });
  await expect(locked).toBeDisabled();
  await axis(page, "checked-transition").first().click({ force: true });
  await expect(locked).toBeChecked();
  const mixed = panel.getByRole("checkbox", { name: "Select all" });
  await expect(mixed).toBeChecked({ indeterminate: true });
  const form = panel.locator("form");
  expect(await form.evaluate((el: HTMLFormElement) => el.checkValidity())).toBe(false);
  const mixedFace = panel.locator("label").filter({ has: page.getByRole("checkbox", { name: "Select all" }) })
    .locator(".swap-indeterminate");
  await expect(mixedFace).toHaveCSS("opacity", "1");
  await panel.focus();
  await page.keyboard.press(tabKey(page));
  await expect(mixed).toBeFocused();
  await page.keyboard.press("Space");
  await expect(mixed).toHaveJSProperty("indeterminate", false);
  await expect(mixed).toBeChecked();
  await expect(mixedFace).toHaveCSS("opacity", "0");
  expect(await form.evaluate((el: HTMLFormElement) => {
    el.reset();
    return [...new FormData(el)];
  })).toEqual([["all", "on"]]);
  await expect(locked).toBeChecked();
  await expect(mixed).toBeChecked();
  await expect(mixed).toHaveJSProperty("indeterminate", false);
  expect(await form.evaluate((el: HTMLFormElement) => el.checkValidity())).toBe(true);
});

test("Field sees the toggle commit before focus leaves", async ({ page }) => {
  const panel = example(page, "field");
  const input = panel.getByRole("checkbox", { name: "Sound" });
  await input.focus();
  await page.keyboard.press("Space");
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 0");
  await panel.locator("form").evaluate((el: HTMLFormElement) => el.reset());
  await expect(input).toBeChecked();
  await panel.focus();
  await expect(panel.locator("output")).toHaveText("Sound: true · commits: 1 · exits: 1");
});

test("initially binary faces are legible in transition order", async ({ page }) => {
  await expect(axis(page, "transition")).toHaveCount(transitions.length);
  await expect(axis(page, "checked-transition")).toHaveCount(transitions.length);
  for (const [i, transition] of transitions.entries()) {
    await expectFace(axis(page, "transition").nth(i), `Night mode ${transition}`, "☀", false);
    const locked = axis(page, "checked-transition").nth(i);
    await expect(locked.getByRole("checkbox")).toBeDisabled();
    await expectFace(locked, `Locked ${transition}`, "Locked", true);
  }
});

test("a checked render consumes mixed even if a parent effect immediately mutes it", async ({ page }) => {
  const panel = example(page, "field");
  const label = panel.locator("label.swap");
  await panel.getByText("Keep muted").click();
  await expectFace(label, "Sound", "Some audible", false, true);
  await panel.getByText("Toggle sound").click();
  await expectFace(label, "Sound", "Muted", false);
  await expect(panel.locator("output")).toHaveText("Sound: false · commits: 0 · exits: 0");
  expect(await panel.locator("form").evaluate((form: HTMLFormElement) => [...new FormData(form)])).toEqual([]);
});

test("the Field owner resolves mixed without a change or Commit", async ({ page }) => {
  const panel = example(page, "field");
  const label = panel.locator("label.swap");
  await expectFace(label, "Sound", "Some audible", false, true);
  for (const checked of [true, false]) {
    await panel.getByText("Toggle sound").click();
    await expect(panel.locator("output")).toHaveText(`Sound: ${checked} · commits: 0 · exits: 0`);
    await expectFace(label, "Sound", checked ? "Audible" : "Muted", checked);
    expect(await panel.locator("form").evaluate((form: HTMLFormElement) => [...new FormData(form)]))
      .toEqual(checked ? [["sound", "on"]] : []);
  }
});

for (const [i, transition] of transitions.entries()) {
  for (const mode of ["native", "owner", "rejected"]) {
    test(`${transition}: ${mode} changes resolve mixed exactly once`, async ({ page }) => {
      const panel = example(page, "mixed");
      const form = panel.locator("form");
      const labels = axis(page, "mixed-transition");
      await expect(labels).toHaveCount(transitions.length);
      const label = labels.nth(i);
      const input = label.getByRole("checkbox");
      const lock = panel.getByText("Lock selection");
      const check = async (face: string, count: number) => {
        const checked = face === "All";
        await expectFace(label, `All items ${transition}`, face, checked, face === "Some");
        await expect(panel.locator("output")).toHaveText(
          `All: ${checked} · writes: ${count} · changes: ${count} · commits: ${count} · origin: ${count ? "User" : ""}`.trim(),
        );
        expect(await form.evaluate((form: HTMLFormElement) => [...new FormData(form)]))
          .toEqual(checked ? transitions.map(name => [name, "all"]) : []);
      };
      await check("Some", 0);
      await lock.click();
      await expect(input).toHaveAttribute("data-locked", "true");
      await form.evaluate((form: HTMLFormElement) => form.reset());
      await check("Some", 0);
      if (mode === "rejected") {
        await input.press("Space");
        await check("None", 1);
        await lock.click();
        await form.evaluate((form: HTMLFormElement) => form.reset());
        await check("None", 1);
        return;
      }
      await lock.click();
      if (mode === "owner") await panel.getByText("Select all").click();
      else await input.press("Space");
      await check("All", mode === "owner" ? 0 : 1);
      await form.evaluate((form: HTMLFormElement) => form.reset());
      await check("All", mode === "owner" ? 0 : 1);
      if (mode === "owner") await panel.getByText("Select none").click();
      else await input.press("Space");
      await lock.click();
      await check("None", mode === "owner" ? 0 : 2);
      await form.evaluate((form: HTMLFormElement) => form.reset());
      await check("None", mode === "owner" ? 0 : 2);
    });
  }
}

test("the mixed Flip correction can be replaced on the face", async ({ page }) => {
  const swaps = axis(page, "mixed");
  await expect(swaps).toHaveCount(2);
  for (const [index, swap] of (await swaps.all()).entries()) {
    await expect(swap.getByRole("checkbox")).toHaveAccessibleName(`Selection ${["Default", "None"][index]}`);
    const mixed = swap.locator(".swap-indeterminate");
    await expect(mixed).toHaveCSS("transform", "none");
    await swap.click();
  }
  await expect(swaps.first().locator(".swap-indeterminate")).not.toHaveCSS("transform", "none");
  await expect(swaps.last().locator(".swap-indeterminate")).toHaveCSS("transform", "none");
  await expect(swaps.last().locator(".swap-indeterminate")).toHaveClass(/^\s*swap-indeterminate\s+transform-none\s*$/);
});
