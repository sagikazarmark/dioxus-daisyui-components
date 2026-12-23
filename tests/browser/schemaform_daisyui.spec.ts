import { expect, type Locator, type Page, test } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

import { axis, expectVaries, openPreview, tabKey } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "schemaform_daisyui" });
});

// Each form is independent, so a locator is always scoped to its Example.
function example(page: Page, slug: string): Locator {
  return page.locator(`[data-example="${slug}"]`);
}

// An affordance rendered as a button, found by its accessible name: the ids
// depend on bind order, the names do not.
function affordance(scope: Locator, name: string | RegExp): Locator {
  return scope.getByRole("button", { name, exact: typeof name === "string" });
}

// The core applies every edit as it happens and the page settles a task later,
// so nothing below is asserted synchronously.
async function eventually<T>(probe: () => Promise<T>, predicate: (value: T) => boolean): Promise<T> {
  await expect.poll(async () => predicate(await probe())).toBe(true);
  return probe();
}

test.describe("styling", () => {
  // The axis row renders one whole form per value; what differs is the layout
  // utilities on the elements the package renders itself, read here off the
  // shell, whose grid gap is one of them.
  test("every appearance renders the shell differently", async ({ page }) => {
    const rendered = await axis(page, "appearance")
      .locator('[data-schemaform-daisyui="shell"]')
      .evaluateAll((shells) => shells.map((shell) => {
        const style = getComputedStyle(shell);
        return [style.display, style.rowGap].join(" ");
      }));

    expectVaries(rendered, "appearance");
  });

  test("appearance None keeps the component classes and nothing else", async ({ page }) => {
    const plain = axis(page, "appearance").nth(1);
    await expect(plain).toHaveAttribute("data-value", "None");

    const shell = plain.locator('[data-schemaform-daisyui="shell"]');
    expect(((await shell.getAttribute("class")) ?? "").trim()).toBe("");

    const submit = plain.locator('[data-schemaform-button="submit"]');
    expect(((await submit.getAttribute("class")) ?? "").trim().split(/\s+/).sort()).toEqual(
      ["btn", "btn-primary"],
    );
  });
});

for (const theme of ["light", "dark"]) {
  test(`checkbox groups, format widgets and advisory findings pass axe in ${theme}`, async ({ page }) => {
    await openPreview(page, { component: "schemaform_daisyui", theme });
    await example(page, "advisory").locator('button[type="submit"]').click();
    // Audit each rendered form, independently of the Preview's tab chrome and
    // the other forms' identically named summary landmarks.
    for (const slug of ["multiple_choice", "formats", "advisory"]) {
      const results = await new AxeBuilder({ page })
        .include(`[data-example="${slug}"] form`)
        .analyze();
      expect(results.violations, slug).toEqual([]);
    }
  });
}

test.describe("controls", () => {
  test("compact density saves height and preserves keyboard presence and findings", async ({ page }) => {
    const variants = example(page, "density");
    const compact = variants.locator('[data-value="Compact"]');
    const normal = variants.locator('[data-value="Default"]');
    const compactBox = await compact.locator("form").boundingBox();
    const normalBox = await normal.locator("form").boundingBox();
    console.log(`density heights: Default=${normalBox!.height}px Compact=${compactBox!.height}px`);
    expect(compactBox!.height).toBeLessThan(normalBox!.height * 0.85);
    const name = compact.getByRole("textbox", { name: "Name", exact: true });
    const set = compact.getByRole("button", { name: "Set Name", exact: true });
    await expect(compact.locator('[data-schemaform-field-header]').filter({has:page.getByRole("button", {name:"Set Name", exact:true})})).toContainText("Name");
    await set.focus();
    await page.keyboard.press("Enter");
    await expect(name).toHaveValue("");
    const inputBox = await name.boundingBox();
    const removeBox = await compact.getByRole("button", {name:"Remove Name",exact:true}).boundingBox();
    expect(removeBox!.y).toBeLessThan(inputBox!.y);
    await compact.locator('button[type="submit"]').click();
    await expect(name).toHaveAttribute("aria-invalid", "true");
    await name.fill("Ada");
    await compact.getByRole("button", {name:"Set Active",exact:true}).click();
    await compact.getByRole("button", {name:"Add Tags",exact:true}).click();
    await compact.locator('button[type="submit"]').click();
    await expect(compact.locator('[data-submitted]')).toHaveText('{"active":false,"name":"Ada","tags":[]}');
    await compact.getByRole("button", {name:"Remove Name",exact:true}).click();
    await compact.locator('button[type="submit"]').click();
    await expect(compact.locator('[data-submitted]')).toHaveText('{"active":false,"tags":[]}');
    for (const option of ["one", "two", "three"]) await compact.getByRole("checkbox", {name:option, exact:true}).check();
    await compact.locator('button[type="submit"]').click();
    await compact.locator('[data-finding-summary] button').filter({hasText:"Tags"}).click();
    await expect(compact.getByRole("checkbox", {name:"one",exact:true})).toBeFocused();
    await compact.getByRole("button", {name:"Remove Tags",exact:true}).click();
    await compact.locator('button[type="submit"]').click();
    await expect(compact.locator('[data-submitted]')).toHaveText('{"active":false}');
    await compact.getByRole("checkbox", {name:"one",exact:true}).check();
    await compact.locator('button[type="submit"]').click();
    await expect(compact.locator('[data-submitted]')).toHaveText('{"active":false,"tags":["one"]}');
    await compact.getByRole("button", {name:"Set Name",exact:true}).focus();
    await page.keyboard.press(tabKey(page));
    await expect(name).toBeFocused();
    await page.setViewportSize({width:960,height:640});
    const overflow = await compact.evaluate(element => element.scrollWidth > element.clientWidth);
    expect(overflow).toBe(false);
    for (const theme of ["light", "dark"]) {
      await page.evaluate(theme => document.documentElement.setAttribute("data-theme", theme), theme);
      const results = await new AxeBuilder({ page }).include('[data-example="density"] [data-value="Compact"] form').analyze();
      expect(results.violations).toEqual([]);
    }
  });
  test("format selects the native input type and write-only takes precedence", async ({ page }) => {
    const scope = example(page, "formats");
    for (const [name, type] of Object.entries({
      email: "email", "idn-email": "email", uri: "url", "uri-reference": "url",
      iri: "url", "iri-reference": "url", date: "date", "date-time": "text",
      time: "text", unknown: "text", plain: "text", number: "text", secret: "password",
    })) {
      const input = scope.locator(`input[name="/${name}"]`);
      await expect(input).toHaveClass(/\binput\b/);
      await expect(input).toHaveAttribute("type", type);
    }
    // No browser picker writes an RFC 3339 zone offset, so these are text with
    // the adapter's placeholder showing the shape.
    for (const name of ["date-time", "time"]) {
      await expect(scope.locator(`input[name="/${name}"]`)).toHaveAttribute("placeholder", /\S/);
    }
  });

  test("the native checkbox writes the boolean", async ({ page }) => {
    const active = example(page, "controls").locator('input[name="/active"]');
    await expect(active).toBeChecked();
    await active.click();
    // A rejected write would resynchronise the checkbox; a stable unchecked
    // state means the core accepted it.
    await expect(active).not.toBeChecked();
  });

  test("a boolean the data leaves out is indeterminate until a click sets true", async ({ page }) => {
    const scope = example(page, "controls");
    const terms = scope.locator('input[name="/terms"]');
    const indeterminate = () => terms.evaluate((element) => (element as HTMLInputElement).indeterminate);
    // The data holds no boolean, so the box must not read as false.
    await expect.poll(indeterminate).toBe(true);
    await expect(terms).not.toBeChecked();
    await expect(terms).toHaveJSProperty("indeterminate", true);
    await expect(terms).toHaveAttribute("aria-required", "true");
    // Assistive technology hears the state as mixed; the description says what it means.
    await expect(terms).toHaveAccessibleDescription("Not set");

    // The first click sets true; the next sets false; neither is indeterminate.
    await terms.click();
    await expect(terms).toBeChecked();
    await expect.poll(indeterminate).toBe(false);
    await expect(terms).not.toHaveAccessibleDescription("Not set");
    await terms.click();
    await expect(terms).not.toBeChecked();
    await expect.poll(indeterminate).toBe(false);
  });

  test("removing an optional boolean returns it to indeterminate", async ({ page }) => {
    const scope = example(page, "controls");
    const marketing = scope.locator('input[name="/marketing"]');
    const indeterminate = () => marketing.evaluate((element) => (element as HTMLInputElement).indeterminate);
    await expect.poll(indeterminate).toBe(true);

    await marketing.click();
    await expect(marketing).toBeChecked();
    await expect.poll(indeterminate).toBe(false);

    await affordance(scope, "Remove Marketing email").click();
    await expect(marketing).not.toBeChecked();
    await expect.poll(indeterminate).toBe(true);
  });

  test("the nullable checkbox shows null as indeterminate and reaches it through set-null", async ({ page }) => {
    const scope = example(page, "controls");
    const newsletter = scope.locator('input[type="checkbox"][name="/newsletter"]');
    const indeterminate = () => newsletter.evaluate((element) => (element as HTMLInputElement).indeterminate);
    await expect.poll(indeterminate).toBe(true);

    // From null, a click makes it a boolean, as the native control toggles.
    await newsletter.click();
    await expect(newsletter).toBeChecked();
    await expect.poll(indeterminate).toBe(false);

    await affordance(scope, "Clear Newsletter").click();
    await expect.poll(indeterminate).toBe(true);
    await expect(newsletter).not.toBeChecked();
  });

  test("write-only widgets rest on their placeholder after every write", async ({ page }) => {
    const scope = example(page, "controls");

    const mfa = scope.locator('select[name="/mfa"]');
    await expect(mfa).toHaveValue("");
    await mfa.selectOption("false");
    await expect(mfa).toHaveValue("");

    const recovery = scope.locator('select[name="/recovery"]');
    await expect(recovery).toHaveValue("");
    await recovery.selectOption({ label: "sms" });
    await expect(recovery).toHaveValue("");

    const secret = scope.locator('input[name="/secret"]');
    await expect(secret).toHaveAttribute("type", "password");
    await expect(secret).toHaveValue("");
  });

  test("an unparseable edit stays as typed behind an error the input references", async ({ page }) => {
    const scope = example(page, "controls");
    const quantity = scope.locator('input[name="/quantity"]');

    await quantity.fill("abc");
    await expect(quantity).toHaveAttribute("aria-invalid", "true");
    await expect(quantity).toHaveValue("abc");
    const errors = scope.locator(`[id="${await quantity.getAttribute("aria-errormessage")}"]`);
    await expect(errors).toContainText("Enter a valid integer.");

    await quantity.fill("2");
    await expect(quantity).toHaveAttribute("aria-invalid", "false");
    await expect(errors).toBeEmpty();
  });
});

test.describe("arrays", () => {
  test("a required array does not require individual choices or a nonempty selection", async ({ page }) => {
    const scope = example(page, "multiple_choice");
    const group = scope.getByRole("group", { name: /^Channels/ });
    await expect(group.getByRole("checkbox")).toHaveCount(2);
    for (const checkbox of await group.getByRole("checkbox").all()) {
      await expect(checkbox).not.toHaveAttribute("aria-required", "true");
      await expect(checkbox).not.toHaveAttribute("required");
      await expect(checkbox).not.toBeChecked();
    }
    await expect(group).toHaveAccessibleName("Channels (required)");
    await expect(group).not.toHaveAttribute("aria-required");
    await affordance(scope, "Remove Legacy topics").click();
    await affordance(scope, "Submit").click();
    await expect.poll(async () => JSON.parse(await scope.getByRole("status", { name: "Submitted topics" }).innerText()).channels)
      .toEqual([]);
  });

  test("multiple choice follows the node, toggles by keyboard, and describes every checkbox", async ({ page }) => {
    const scope = example(page, "multiple_choice");
    const group = scope.getByRole("group", { name: "Topics", exact: true });
    const rust = group.getByRole("checkbox", { name: "Rust", exact: true });
    const dioxus = group.getByRole("checkbox", { name: "Dioxus", exact: true });
    await expect(rust).toHaveClass(/\bcheckbox\b/);
    await expect(rust).toBeChecked();
    await expect(dioxus).not.toBeChecked();
    await dioxus.focus();
    await page.keyboard.press("Space");
    await expect(dioxus).toBeChecked();
    await rust.uncheck();
    await affordance(scope, "Reset topics").click();
    await expect(rust).toBeChecked();
    await expect(dioxus).not.toBeChecked();
    for (const checkbox of await group.getByRole("checkbox").all()) {
      const ids = (await checkbox.getAttribute("aria-describedby"))?.split(/\s+/) ?? [];
      expect(ids.length).toBeGreaterThan(0);
      for (const id of ids) await expect(scope.locator(`[id="${id}"]`)).toHaveCount(1);
    }
    const legacy = scope.getByRole("group", { name: "Legacy topics", exact: true });
    await expect(legacy.locator("[data-incompatible-value]")).toContainText("retired");
    const incompatibleId = await legacy.locator("[data-incompatible-value]").getAttribute("id");
    await expect(legacy.getByRole("checkbox").first()).toHaveAttribute("aria-describedby", new RegExp(incompatibleId!));
    await affordance(scope, "Remove Legacy topics").click();
    await dioxus.check();
    await affordance(scope, "Submit").click();
    await expect.poll(async () => JSON.parse(await scope.getByRole("status", { name: "Submitted topics" }).innerText()).topics.sort())
      .toEqual(["Dioxus", "Rust"]);
  });

  test("multiple choice can be removed, recreated by a toggle, and focused from a finding", async ({ page }) => {
    const scope = example(page, "multiple_choice");
    const group = scope.getByRole("group", { name: "Topics", exact: true });
    await affordance(scope, "Remove Topics").click();
    await expect(group.getByRole("checkbox", { checked: true })).toHaveCount(0);
    const rust = group.getByRole("checkbox", { name: "Rust", exact: true });
    await rust.check();
    await rust.uncheck();
    await affordance(scope, "Submit").click();
    await scope.locator("[data-finding-summary]").getByRole("button", { name: "Value does not satisfy minItems." }).click();
    await expect(group.getByRole("checkbox").first()).toBeFocused();
    for (const checkbox of await group.getByRole("checkbox").all()) {
      await expect(checkbox).toHaveAttribute("aria-invalid", "true");
      const errorsId = await checkbox.getAttribute("aria-errormessage");
      expect(errorsId).toBeTruthy();
      await expect(scope.locator(`[id="${errorsId}"]`)).toContainText("Value does not satisfy minItems.");
      expect((await checkbox.getAttribute("aria-describedby"))!.split(/\s+/)).toContain(errorsId);
      for (const id of (await checkbox.getAttribute("aria-describedby"))!.split(/\s+/)) {
        await expect(scope.locator(`[id="${id}"]`)).toHaveCount(1);
      }
    }
  });

});

test("advisory submission presents warnings and switching mode restores error framing", async ({ page }) => {
  const scope = example(page, "advisory");
  const submit = scope.locator('button[type="submit"]');
  await expect(submit).toHaveText("Submit");
  await expect(submit).toHaveClass(/\bbtn-warning\b/);
  await submit.focus();
  await page.keyboard.press("Enter");
  await expect(scope.getByRole("status", { name: "Submission result" })).toHaveText("Advisory submission: 2 findings");
  await expect(submit).toBeFocused();
  await expect(scope.locator(".alert-warning")).toBeVisible();
  await expect(scope.locator('[data-schemaform-daisyui="string"] [data-finding]')).toHaveClass(/\btext-warning\b/);
  await expect(scope.locator('[data-schemaform-daisyui="multiple-choice"] [data-finding]')).toHaveClass(/\btext-warning\b/);
  await scope.getByRole("checkbox", { name: "Advisory mode" }).click();
  await expect(submit).toHaveClass(/\bbtn-primary\b/);
  await expect(scope.locator(".alert-error")).toBeVisible();
  // Both findings block gated submission and concern the entered value, so both are errors.
  await expect(scope.locator('[data-schemaform-errors] [data-finding]')).toHaveCount(2);
  await expect(scope.locator('[data-schemaform-daisyui="multiple-choice"] [data-schemaform-errors]')).toHaveClass(/\btext-error\b/);
});

test.describe("button classes", () => {
  // Every button the renderers draw names its role; a role the host left alone
  // keeps the package's own classes.
  test("every renderer button carries its role and, unset, the package's look", async ({ page }) => {
    const overview = example(page, "overview");
    const presence = overview.locator('[data-schemaform-button="presence"]').first();
    await expect(presence).toHaveClass(/\bbtn-sm\b/);
    await expect(overview.locator('[data-schemaform-button="submit"]')).toHaveClass(/\bbtn-primary\b/);

    const advisory = example(page, "advisory");
    await advisory.locator('[data-schemaform-button="submit"]').click();
    await expect(advisory.locator('[data-schemaform-button="finding"]').first()).toHaveClass(/\blink\b/);
  });

  test("a role given a class renders btn and the class in place of the package's look", async ({ page }) => {
    const scope = example(page, "buttons");
    const presence = scope.locator('[data-schemaform-button="presence"]').first();
    await expect(presence).toHaveClass(/\bbtn\b/);
    await expect(presence).toHaveClass(/\bbtn-ghost\b/);
    await expect(presence).toHaveClass(/\bbtn-xs\b/);
    await expect(presence).not.toHaveClass(/\bbtn-sm\b/);

    const submit = scope.locator('[data-schemaform-button="submit"]');
    await expect(submit).toHaveClass(/\bbtn-secondary\b/);
    await expect(submit).not.toHaveClass(/\bbtn-primary\b/);
  });
});

test.describe("read-only", () => {
  test("read-only values stay in the tab order and a constant does not", async ({ page }) => {
    const scope = example(page, "controls");
    await expect(scope.locator('output[name="/reference"]')).toHaveAttribute("tabindex", "0");
    await expect(scope.locator('output[name="/tier"]')).toHaveAttribute("tabindex", "-1");
  });

  test("a read-only form shows output, offers no presence or submit, and comes back", async ({ page }) => {
    const scope = example(page, "read_only");
    const name = scope.locator('output[name="/name"]');
    await expect(name).toHaveText("Ada");
    await expect(name).toHaveAttribute("tabindex", "0");
    await expect(scope.locator('[data-schemaform-button="presence"]')).toHaveCount(0);
    await expect(scope.locator('[data-schemaform-button="submit"]')).toHaveCount(0);

    // Keyboard users still reach the values.
    await name.focus();
    await expect(name).toBeFocused();

    await scope.getByRole("checkbox", { name: "Read-only" }).click();
    await expect(scope.locator('input[name="/name"]')).toHaveValue("Ada");
    await expect(scope.locator('[data-schemaform-button="submit"]')).toHaveCount(1);
  });
});
