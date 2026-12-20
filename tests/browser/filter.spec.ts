import { expect, test, type Page } from "@playwright/test";

import { example, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "filter" });
});

// Negative assertions must observe both the deferred reset and its render.
function settleReset(page: Page) {
  return page.evaluate(() => new Promise<void>(resolve =>
    setTimeout(() => requestAnimationFrame(() => resolve()), 0)));
}

test("the browser narrows the choices independently and clearing restores Tab entry", async ({ page }) => {
  const panel = example(page, "overview");
  const medium = panel.getByRole("radiogroup", { name: "Medium" });
  const format = panel.getByRole("radiogroup", { name: "Format" });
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
  await panel.focus();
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
  await expect(form.getByRole("radio", { name: "Lake" })).toBeFocused();
  await expect(panel.getByText("Focus exits: 0")).toBeVisible();
  await expect(form.locator(":checked")).toHaveCount(0);
  await form.getByRole("radio", { name: "City" }).click();
  await expect(panel.locator("output")).toHaveText("Scene: city · commits: 2");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 2");
  await expect(form.locator(":checked")).toHaveCount(0);
  await form.getByRole("radio", { name: "Lake" }).click();
  await expect(form.locator(":checked")).toHaveValue("lake");
});

test("keyboard reset commits once, restores focus and leaves an empty reset inert", async ({ page }) => {
  const panel = example(page, "reset");
  const form = panel.locator("form");
  await form.getByRole("button", { name: "Clear scene" }).press("Space");
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
  await expect(form.getByRole("radio", { name: "Lake" })).toBeFocused();
  await expect(form.getByRole("radio", { name: "Lake" })).not.toHaveCSS("outline-style", "none");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await settleReset(page);
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
  await expect(form.locator(":checked")).toHaveCount(0);
});

test("a canceled reset click cannot commit a later scripted reset", async ({ page }) => {
  const panel = example(page, "reset");
  const form = panel.locator("form");
  await form.evaluate(el => el.addEventListener("click", event => event.preventDefault(), { once: true }));
  await form.getByRole("button", { name: "Clear scene" }).click();
  await settleReset(page);
  await expect(form.locator(":checked")).toHaveValue("lake");
  await expect(panel.locator("p")).toContainText("Writes: 0 · changes: 0");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
});

test("a canceled bubbling click cannot lend its origin to a same-task reset", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    window.addEventListener("click", event => event.preventDefault(), { once: true });
    form.querySelector<HTMLInputElement>("[type=reset]")!.click();
    form.reset();
  });
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
});

for (const stage of ["target", "bubble"]) {
  test(`scripted resets at click ${stage} leave the native activation intact`, async ({ page }) => {
    const panel = example(page, "reset");
    const form = panel.locator("form");
    await form.evaluate((form: HTMLFormElement, stage) => {
      const button = form.querySelector<HTMLInputElement>("[type=reset]")!;
      (stage === "target" ? button : form).addEventListener("click", () => {
        form.addEventListener("reset", event => event.preventDefault(), { once: true });
        form.reset();
        if (stage === "bubble") {
          form.addEventListener("reset", event => event.preventDefault(), { once: true });
          form.reset();
        }
      }, { once: true });
      button.click();
    }, stage);
    await settleReset(page);
    await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
    await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
    await expect(form.getByRole("radio", { name: "Lake" })).toBeFocused();
  });
}

for (const canceledFirst of [false, true]) {
  test(`stopping reset propagation only affects delivery (canceled first: ${canceledFirst})`, async ({ page }) => {
    const panel = example(page, "reset");
    await panel.locator("form").evaluate((form: HTMLFormElement, cancel) => {
      form.addEventListener("reset", event => {
        event.stopPropagation();
        if (cancel) event.preventDefault();
      }, { once: true });
      if (cancel) form.reset();
      form.querySelector<HTMLInputElement>("[type=reset]")!.click();
    }, canceledFirst);
    await settleReset(page);
    await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
    await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
  });
}

test("the first accepted reset wins when script and default action both succeed", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    form.addEventListener("click", () => {
      form.reset();
      form.reset();
    }, { once: true });
    form.querySelector<HTMLInputElement>("[type=reset]")!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
});

test("a deferred clear respects focus moved outside the group", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.getByRole("button", { name: "Clear scene" }).focus();
  const outside = panel.getByText("Set city");
  await outside.evaluate(button => {
    button.closest("[data-example-content]")!.querySelector<HTMLInputElement>("[type=reset]")!.click();
    button.focus();
  });
  await settleReset(page);
  await expect(outside).toBeFocused();
  await expect(panel.getByText("Focus exits: 1")).toBeVisible();
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
});

test("an empty optional group submits nothing until a choice is available and selected", async ({ page }) => {
  const form = example(page, "empty").locator("form");
  const group = form.getByRole("radiogroup", { name: "Print size" });
  await expect(group).toHaveCount(1);
  await expect(group.getByRole("radio")).toHaveCount(0);
  expect(await form.evaluate((el: HTMLFormElement) => el.checkValidity())).toBe(true);
  const data = () => form.evaluate((el: HTMLFormElement) => [...new FormData(el)]);
  expect(await data()).toEqual([]);
  await form.getByText("Load sizes").click();
  await group.getByRole("radio", { name: "A4" }).click();
  expect(await data()).toEqual([["size", "a4"]]);
});

for (const activation of ["button", "script"]) {
  test(`canceling the reset event from a ${activation} prevents writes even late in bubbling`, async ({ page }) => {
    const panel = example(page, "reset");
    const form = panel.locator("form");
    const reset = form.getByRole("button", { name: "Clear scene" });
    for (const late of [false, true]) {
      await form.evaluate((el, late) => {
        (late ? window : el).addEventListener("reset", event => event.preventDefault(), { once: true });
      }, late);
      if (activation === "button") await reset.click();
      else await form.evaluate((el: HTMLFormElement) => el.reset());
      await settleReset(page);
      await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 0");
      await expect(panel.locator("p")).toContainText("Writes: 0 · changes: 0");
      await expect(form.getByRole("radio", { checked: true })).toHaveValue("lake");
      expect(await form.evaluate((el: HTMLFormElement) => [...new FormData(el)])).toEqual([["scene", "lake"]]);
    }
    // Cancel an activation and immediately reset again, in the same task.
    await form.evaluate((el: HTMLFormElement) => {
      window.addEventListener("reset", event => event.preventDefault(), { once: true });
      el.querySelector<HTMLInputElement>("[type=reset]")!.click();
      el.reset();
    });
    await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
    await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
  });
}

test("controlled reset rejection preserves the choice and reports each origin once", async ({ page }) => {
  const panel = example(page, "reset");
  const form = panel.locator("form");
  await panel.getByText("Lock scene").click();
  await form.getByRole("button").click();
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
  await expect(form.getByRole("radio", { checked: true })).toHaveValue("lake");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await expect(panel.locator("p")).toHaveText("Writes: 2 · changes: 2 · origin: Programmatic");
  await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 1");
  expect(await form.evaluate((el: HTMLFormElement) => [...new FormData(el)])).toEqual([["scene", "lake"]]);
});

for (const stage of ["before", "during"]) {
  test(`rejected resets ${stage} a click leave its User proposal intact`, async ({ page }) => {
    const panel = example(page, "reset");
    await panel.getByText("Lock scene").click();
    await panel.locator("form").evaluate((form: HTMLFormElement, stage) => {
      if (stage === "before") form.reset();
      else form.addEventListener("click", () => {
        form.reset();
        form.reset();
      }, { once: true });
      form.querySelector<HTMLInputElement>("[type=reset]")!.click();
    }, stage);
    await settleReset(page);
    const attempts = stage === "before" ? 2 : 3;
    await expect(panel.locator("p")).toHaveText(`Writes: ${attempts} · changes: ${attempts} · origin: User`);
    await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 1");
    await expect(panel.getByRole("radio", { checked: true })).toHaveValue("lake");
  });
}

test("a deferred reset cannot clear a newer selection", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    form.reset();
    form.querySelector<HTMLInputElement>('[value="city"]')!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: city · commits: 1");
  await expect(panel.getByRole("radio", { checked: true })).toHaveValue("city");
});

test("even a rejected radio change supersedes a pending reset", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.getByText("Lock scene").click();
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    form.reset();
    form.querySelector<HTMLInputElement>('[value="city"]')!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 1");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
  await expect(panel.getByRole("radio", { checked: true })).toHaveValue("lake");
});

test("returning to the original choice still supersedes a pending reset", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    form.reset();
    form.querySelector<HTMLInputElement>('[value="city"]')!.click();
    form.querySelector<HTMLInputElement>('[value="lake"]')!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 2");
  await expect(panel.locator("p")).toHaveText("Writes: 2 · changes: 2 · origin: User");
  await expect(panel.getByRole("radio", { checked: true })).toHaveValue("lake");
});

test("an owner can restore the original choice after a native change in the reset task", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.evaluate(root => {
    const form = root.querySelector("form")!;
    form.reset();
    form.querySelector<HTMLInputElement>('[value="city"]')!.click();
    [...root.querySelectorAll("button")].find(button => button.textContent === "Set lake")!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 1");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: User");
  await expect(panel.getByRole("radio", { checked: true })).toHaveValue("lake");
});

for (const [loading, final] of [[false, "city"], [false, "lake"], [true, "lake"]] as const) {
  test(`owner writes supersede pending resets (final: ${final}, loading: ${loading})`, async ({ page }) => {
    const panel = example(page, "reset");
    const reload = panel.getByText("Simulate loading");
    if (loading) await reload.click();
    await panel.evaluate((root, final) => {
      const form = root.querySelector("form")!;
      const set = (scene: string) => [...root.querySelectorAll("button")]
        .find(button => button.textContent === `Set ${scene}`)!.click();
      form.reset();
      form.querySelector<HTMLInputElement>("[type=reset]")!.click();
      set("city");
      if (final === "lake") set("lake");
    }, final);
    await settleReset(page);
    await expect(panel.locator("output")).toHaveText(`Scene: ${final} · commits: 0`);
    await expect(panel.locator("p")).toContainText("Writes: 0 · changes: 0");
    if (loading) await reload.click();
    await expect(panel.getByRole("radio", { checked: true })).toHaveValue(final);
    expect(await panel.locator("form").evaluate((form: HTMLFormElement) => [...new FormData(form)]))
      .toEqual([["scene", final]]);
  });
}

test("an unrelated owner render keeps a pending reset valid", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.getByText("Simulate loading").evaluate((button: HTMLButtonElement) => {
    button.closest("[data-example-content]")!.querySelector<HTMLFormElement>("form")!.reset();
    button.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
});

for (const initial of ["lake", "city"]) {
  test(`switching the owner during reset preserves its selection (from ${initial})`, async ({ page }) => {
    const panel = example(page, "reset");
    const alternate = panel.getByRole("button", { name: "Alternate scene" });
    if (initial === "city") await panel.getByText("Set city").click();
    await expect(panel.locator("output")).toHaveText(`Scene: ${initial} · commits: 0`);
    await alternate.evaluate((button: HTMLButtonElement) => {
      button.closest("[data-example-content]")!.querySelector<HTMLInputElement>("[type=reset]")!.click();
      button.click();
    });
    await settleReset(page);
    await expect(alternate).toHaveAttribute("aria-pressed", "true");
    await expect(panel.locator("p")).toContainText("Writes: 0 · changes: 0");
    await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 0");
    await expect(panel.getByRole("radio", { checked: true })).toHaveValue("lake");
    await panel.getByRole("button", { name: "Clear scene" }).click();
    await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
    await alternate.click();
    await expect(panel.locator("output")).toHaveText(`Scene: ${initial} · commits: 1`);
  });
}

test("a reset after a selection in the same task clears the new choice", async ({ page }) => {
  const panel = example(page, "reset");
  await panel.locator("form").evaluate((form: HTMLFormElement) => {
    form.querySelector<HTMLInputElement>('[value="city"]')!.click();
    form.reset();
  });
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 1");
  await expect(panel.locator("p")).toHaveText("Writes: 2 · changes: 2 · origin: Programmatic");
  await expect(panel.locator(":checked")).toHaveCount(0);
});

test("owner writes invalidate both explicit and Field resets, then each form resets independently", async ({ page }) => {
  const panel = example(page, "presets");
  await panel.evaluate(root => {
    const [format, paper] = root.querySelectorAll("form");
    format.reset();
    paper.reset();
    const buttons = [...root.querySelectorAll("button")];
    buttons.find(b => b.textContent === "Poster")!.click();
    buttons.find(b => b.textContent === "Proof")!.click();
  });
  await settleReset(page);
  await expect(panel.locator("output")).toHaveText("Format: small · paper: plain");
  await panel.getByRole("button", { name: "Clear paper" }).click();
  await expect(panel.locator("output")).toHaveText("Format: small · paper:");
  await panel.evaluate(root => {
    const [format, paper] = root.querySelectorAll("form");
    [...root.querySelectorAll("button")].find(b => b.textContent === "Poster")!.click();
    format.reset();
    paper.reset();
    root.querySelector<HTMLButtonElement>("button[aria-pressed]")!.click();
  });
  await settleReset(page);
  await expect(panel.locator("form")).toHaveCount(1);
  await panel.getByText("Show paper").click();
  await expect(panel.locator("output")).toHaveText("Format: · paper: glossy");
  await expect(panel.getByRole("radio", { name: "Glossy" })).toBeChecked();
});

test("a scripted reset clears a retained choice while the options are loading", async ({ page }) => {
  const panel = example(page, "reset");
  const loading = panel.getByRole("button", { name: "Simulate loading" });
  await loading.click();
  await expect(panel.locator('input[type="radio"]')).toHaveCount(0);
  await expect(panel.locator("output")).toHaveText("Scene: lake · commits: 0");
  await panel.locator("form").evaluate((form: HTMLFormElement) => form.reset());
  await expect(panel.locator("output")).toHaveText("Scene: · commits: 0");
  await expect(panel.locator("p")).toHaveText("Writes: 1 · changes: 1 · origin: Programmatic");
  await loading.click();
  await expect(panel.getByRole("radio")).toHaveCount(2);
  await expect(panel.locator(":checked")).toHaveCount(0);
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
  await expect(example(page, "form").locator("output")).toHaveText("Submitted: order");
  await form.evaluate((el: HTMLFormElement) => el.reset());
  await settleReset(page);
  expect(await data()).toEqual([["q", ""], ["stock", "order"]]);
  await form.getByRole("radio", { name: "Preorder" }).press("ArrowLeft");
  await form.getByRole("button", { name: "Search prints" }).click();
  await expect(example(page, "form").locator("output")).toHaveText("Submitted: stocked");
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
