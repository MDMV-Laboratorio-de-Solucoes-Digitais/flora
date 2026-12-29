# Axis 3 — UX & accessibility for the first-run setup wizard

## Question

What UX and accessibility patterns make a first-run setup wizard in a Svelte 5 / SvelteKit app feel friendly, low-effort and WCAG 2.2 AA compliant, while auto-detected values are clearly distinguished from operator-entered values?

## Findings

### A. WCAG 2.2 AA contract for a multi-step setup flow

- **Redundant entry (3.3.7, A).** Information previously entered or provided that is required again in the same process must be auto-populated or available to select; exceptions are essential re-entry, security, or no-longer-valid data. [EV][S1] (WCAG 2.2 Recommendation published 2023-10-05; Understanding docs accessed 2026-12-28). GOV.UK matches in practice: ask for a piece of information only once, and pre-populate fields or carry forward previous answers as a selectable option. [EV][S16]
- **Labels and input purpose (3.3.2, A; 1.3.5, AA).** Every control needs a visible label/instruction; personal-data inputs need correct `autocomplete` tokens (e.g. `organization` for workspace name, `email`, `username`). [EV][S4][S5][S29] GOV.UK makes the step's `<label>` or `<legend>` the page heading so screen readers hear the question once, and each page heading must be specific to that step. [EV][S16][S24]
- **Error identification and suggestion (3.3.1, A; 3.3.3, AA).** Errors must identify the item and be described in text; a correction suggestion should be given (e.g. "Please provide a valid email address in the format name@domain.com" passes both). Browser-default validation messages are often too generic. [EV][S2][S3]
  - GOV.UK validation: re-display the form with the user's values intact, prefix the page `<title>` with "Error: ", render an error summary at the top of `<main>` and move keyboard focus to it, render an inline error message next to each failing field, and disable native HTML5 validation (`novalidate`, no `required` attribute). [EV][S21][S19][S20]
  - Error summary: heading "There is a problem", `role="alert"`, links to every failing field, wording identical to the inline messages; error messages include a visually hidden "Error:" prefix. [EV][S19][S20]
  - WAI forms tutorial: dynamic error lists go in a prominent top container with `role="alert"`; inline feedback combines a message with a visual cue (error icon + red border, success check + green border), and fields point to their error text with `aria-describedby`. [EV][S28]
- **Accessible authentication (3.3.8, AA).** No cognitive function test; support password-manager entry and paste (and offer an alternative/mechanism for recognition or personal-content tests). [EV][S6] The existing bootstrap password field allows manual typing/paste, strong-password generation, copy, reveal toggle, a persistent hint via `aria-describedby`, and a polite status region — keep these behaviours in the wizard's admin step. [EV][L3]
- **Focus not obscured (2.4.11, AA).** Sticky headers/footers must not completely hide a focused element; `scroll-padding` is a sufficient technique, and a sticky footer/header that hides focused elements is failure F110. [EV][S7] A wizard with a fixed bottom "Continuar/Voltar" bar therefore needs `scroll-padding-bottom` (or a non-overlapping footer) and keyboard testing on short viewports. [INF from S7]
- **Target size (2.5.8, AA).** Pointer targets at least 24×24 CSS px unless spacing, equivalent, inline, user-agent, or essential exceptions apply. [EV][S8] Current Flora controls: Button default `h-8` (32 px), `sm` `h-7` (28 px), `xs`/`icon-xs` `size-6`/`h-6` (24 px), Input `h-8` (32 px), Badge `h-5` (20 px). [EV][L11] A linked Badge is below 24 px and only passes via spacing/inline exception — do not use a bare 20 px Badge as a primary "Alterar" target. [INF]
- **Status messages (4.1.3, AA).** Status messages must be programmatically determinable via role/properties (`role="status"`, `role="alert"`, `aria-live`) so AT announces them without focus; putting `role="alert"`/`aria-live="assertive"` on unimportant, non-time-sensitive content is listed as a failure. [EV][S9] USWDS guidance: `role="status"` for success/advisory messages, `role="alert"` for errors/emergencies, `role="region"` + accessible name for informational/warning alerts. [EV][S26] The APG alert pattern also states alerts must not affect keyboard focus. [EV][S37]
- **Consistent help (3.2.6, A).** If help mechanisms (contact link, chat, phone, self-help) are present, they must appear in the same relative order on each page/step. [EV][S10]
- **Not colour-only (1.4.1, A) and contrast (1.4.11 AA; 2.4.7 AA).** Never use colour as the only means to distinguish state/source (identifying error fields by colour alone is failure F81); use text or shape in addition. [EV][S11] Non-text UI state/focus indicators need 3:1 contrast, and keyboard focus must remain visible. [EV][S12][S13] USWDS alert guidance now recommends starting alert text with the alert type, and GOV.UK task statuses use colour **and** a short text descriptor. [EV][S26][S18]
- **Error prevention / review (3.3.4, AA).** Where a submission modifies user-controllable data, provide a mechanism to review, confirm and correct before finalizing (or make it reversible / error-checked). [EV][S14]

### B. Flow structure, progress and review

- **One thing per page.** GOV.UK starts with one decision/question/information per page because it helps users understand the task, focus, navigate unfamiliar processes, use mobile, and recover from errors; merge pages only when research supports it. [EV][S15]
- **Step page anatomy.** GOV.UK question pages require a back link, a page heading, and a continue button; never reuse the same heading on multiple pages; keep browser back working; show section context with a caption if needed. [EV][S16]
- **Progress indicators are optional and fragile.** GOV.UK says test the form without one first, improve order/type/number of questions before adding one; a simple "Question 3 of 9" caption is acceptable when tested. Do **not** use indicators that show all questions at once, let users navigate to previous questions, and show the current question — they are often unnoticed, take space, scale poorly on mobile, confuse some users, are hard to label, and several services removed them with no negative effect. [EV][S16]
- **USWDS step indicator.** Use for three or more high-level steps in a linear process; it complements back/next navigation rather than being navigation itself; mark the current step with `aria-current="true"`, include visually hidden "completed"/"not completed" text, use colour + text treatment for the current step, keep navigation in a separate button group, and skip it for short (<3 sections), conditional, or nonlinear forms. [EV][S25]
- **Task list alternative.** If setup tasks may be completed in any order (e.g. optional OIDC/email steps deferred), use a task list: statuses "Completed", "Incomplete", "Cannot start yet" with colour + text; link the whole row and connect it to its status with `aria-describedby`; users may proceed only when all tasks are Completed (or as business rules allow). [EV][S17][S18]
- **Review before submit.** GOV.UK's check-answers pattern gives each answer a summary-list row, a value, and a "Change" link carrying the field name in visually hidden text for screen readers (e.g. "Change <span class="visually-hidden">home address</span>"); the page title states what happens next and a single confirmation button submits. [EV][S22][S23]
- **Existing Flora state.** Bootstrap currently lives inside the login card as a single form (workspace name, admin e-mail, generated password, confirm-saved checkbox, "Criar workspace"), with no discovery step, progress, or review screen. [EV][L2]

### C. Svelte 5 / SvelteKit implementation patterns

- **Route announcements.** SvelteKit injects a live region that reads the new `<title>` after client-side navigation; every page must have a unique descriptive title. [EV][S31] Put the step title in `<svelte:head><title>…</title></svelte:head>`, e.g. "Etapa 2 de 4 · E-mail · Configuração Flora". [INF from S31]
- **Focus management across steps.** SvelteKit focuses `<body>` after each navigation and enhanced form submission — unless an element has `autofocus` — and `afterNavigate` allows custom focus (e.g. focus the `<h1 tabindex="-1">` or error summary). `goto(..., { reset: false })` preserves scroll/focus only if the focused element survives; otherwise focus is lost. [EV][S31]
- **Avoid `autofocus`.** Svelte's compiler warns `a11y_autofocus`, and SvelteKit treats `autofocus` as an override of its focus reset, which has AT implications. Prefer programmatic focus after `tick()`/`afterNavigate`. [EV][S31][S33]
- **Svelte 5 form state.** `bind:value`, `bind:checked`, `bind:group`, and function bindings (`bind:value={() => v, (v) => …}`, Svelte ≥5.9) cover inputs/radios/checkboxes; the repo uses Svelte `^5.63.0`. [EV][S32][L8] Compiler a11y warnings (`a11y_label_has_associated_control`, `a11y_consider_explicit_label`, `a11y_no_static_element_interactions`, `a11y_autofocus`) catch markup-level mistakes at `svelte-check`/build time, but not flow-level criteria such as redundant entry, error focus or status politeness. [EV][S33][INF]
- **Available primitives.** Repo ships shadcn-svelte 1.8.2, bits-ui `^2.24.3`, Tailwind 4.3.5, `@lucide/svelte`; UI kit has Alert, Button, Card, Input, Label, Badge, Dialog but **no** Field/Step/Wizard component. [EV][L1][L8] Label is Bits UI `Label.Root` forwarded with `for`/id semantics. [EV][S36]
- **Existing Flora form patterns worth keeping.**
  - `PasswordGeneratorField` links hint through `aria-describedby={`${id}-hint`}` and announces outcomes in a `role="status" aria-live="polite"` region; icons are `aria-hidden="true"` with visible text labels. [EV][L3]
  - `PasswordChangeForm` sets `aria-invalid` on failing inputs and focuses the invalid field via a `fail(message, field)` helper, but its `role="alert"` message sits below the form with no `aria-describedby`/error summary. [EV][L4]
  - `MemberManager` focuses a `tabindex="-1" role="alert"` error container via `tick()` and links the email input to it with `aria-describedby="member-submit-error"`. [EV][L6]
  - Login bootstrap uses `Label for` + `Input id` + `autocomplete="organization"`/`"username"`, `novalidate`, and a `role="alert"` error paragraph. [EV][L2]
- **Svelte error-summary pattern [INF, mechanics]:** keep `errors: {fieldId, message}[]`; on failed submit/save `await tick()`, then focus the summary container (`tabindex="-1"`); give each summary link the same message as the inline `Field.Error`; add `aria-invalid` and `aria-describedby` pointing to both hint and error ids. GOV.UK supplies the layout/wording requirements; the Svelte mechanics are inferred from S31/S33 and the existing `tick()` focus pattern in L6. [EV][S19][S20][S21][INF]
- **Status vs alert components.** `ui/alert/alert.svelte` hard-codes `role="alert"` by default, so it should not carry non-urgent detection progress/success without passing `role="status"` (or using a dedicated status notice); WCAG 4.1.3 lists assertive non-urgent announcements as a failure. [EV][L5][S9][INF]
- **shadcn-svelte form wiring.** Docs recommend Formsnap + Superforms + Zod for automatic ids/`aria-invalid`/`aria-describedby`, and the newer `Field` family (`Field.Label for`, `Field.Description`, `Field.Error`, `aria-invalid` on the input) for layout; Formsnap is not in Flora's dependencies, and Field examples still show explicit `for`/`id` and `aria-invalid`. Either wire explicit ids/aria in a small local field wrapper or adopt Field/Formsnap — a dependency decision, not a blocker. [EV][S34][S35][L8][INF]
- **Automated checks.** Flora e2e runs `@axe-core/playwright` with tags `wcag2a, wcag2aa, wcag21a, wcag21aa, wcag22aa` on selected routes. [EV][L7][L9] Axe is necessary but not sufficient: focus order/focus after navigation, obscured focus, redundant entry, error-summary focus, and live-region behaviour need manual keyboard/screen-reader tests. [INF][NV]

### D. Labelling auto-detected, suggested, operator-entered and missing values

No WAI-ARIA or HTML standard defines "value provenance"; the pattern below is an inference anchored in the cited WCAG, GOV.UK and USWDS rules. [INF]

- **Prefill first, keep editable.** 3.3.7 explicitly recognises auto-population or selection as the accessible way to avoid re-entry; GOV.UK pre-populates/carries forward and Check answers exposes Change links for every value. [EV][S1][S16][S22] Never hide a detected field or make it read-only: the operator must be able to inspect and correct a wrong guess before submit. [INF]
- **Visible badge = icon + text, never colour alone.** Use one persistent text label per provenance state (pt-BR drafts):
  - `Detectado automaticamente` — prefilled; hint "Detectado a partir de <fonte>. Revise ou edite se necessário."
  - `Sugerido — confirme` — medium confidence; require an explicit "Usar sugestão" action instead of silently filling, or show prefilled with confirmation.
  - `Não detectado — precisa de atenção` / `Informe manualmente` — empty field plus a concrete instruction or next step (3.3.3 suggestion).
  - `Editado por você` — replaces the detected label after operator input; optionally offer "Restaurar valor detectado".
  This uses icon + text (USWDS alert: start text with the alert type; WAI notifications: message + icon/border; GOV.UK statuses: colour + descriptor), satisfying 1.4.1 and giving screen-reader text instead of a colour swatch. [EV][S11][S18][S26][S28][INF for labels]
- **Put provenance in the accessible description too.** Add the source sentence to the field hint (linked with `aria-describedby` together with any format/help text) so AT users hear "E-mail do remetente, Detectado automaticamente a partir de example.com, Você pode editar"; mark decorative icons `aria-hidden="true"`. [EV][S29][S28][L3][INF for copy]
- **Do not use placeholders for provenance or instructions.** WAI notes placeholders usually have lower contrast and disappear once the user types, preventing people from checking their answers before submit. [EV][S29]
- **Confidence is communicated by behaviour, not a raw score.** Suggested mapping: high confidence → prefilled + "Detectado automaticamente"; medium → suggestion + "Usar sugestão"; low/none → empty + guidance/help link. If a confidence percentage is shown, it needs a text explanation, not just a colour bar (1.4.1, 3.3.3). [INF anchored to S3/S11]
- **Detection updates are status messages.** Announce a summary in a polite live region (`role="status"`), e.g. "Detecção concluída: 6 campos preenchidos automaticamente, 2 precisam de atenção", without moving focus; never overwrite a field the operator has already typed into when late detection results arrive. [EV][S9][INF]
- **Review screen shows provenance.** In the check-answers step, show each value with its provenance tag and a per-row "Alterar" link whose accessible name includes the field (visually hidden suffix), then a single confirm action; this gives the review/confirm mechanism of 3.3.4 and the GOV.UK check-answers affordance. [EV][S14][S22][S23][INF for tag placement]
- **Tooltips are not the place for critical provenance.** Hover/focus-only content must be dismissible, hoverable and persistent (1.4.13); persistent hint text is safer for source/confidence explanations. [EV][S38]
- **Secrets excluded from announcements.** The generated password is a credential; announce only that it was generated/filled, never its value in a live region, and keep paste/password-manager support (3.3.8). Existing generator already follows this. [EV][S6][S9][L3][INF]
- **Copy discipline.** All new strings, including `aria-label`/visually hidden text, belong in `apps/frontend/src/lib/i18n/pt-BR.ts` as `t['...']` keys; the table is flat and pt-BR only. [EV][L10]

## Evidence against / tradeoffs

- **Progress indicators can hurt more than help.** GOV.UK advises testing without one; overview steppers are often unnoticed, consume mobile space, confuse some users, and are hard to label/scale; a 12-step indicator was removed with no effect on completion rates or times. For a short wizard, a simple text counter ("Etapa 2 de 4") in the heading/caption is enough. [EV][S16][INF]
- **One-thing-per-page can feel slow for an internal operator.** GOV.UK allows grouping related questions for internal services where users repeat and switch tasks; Flora's first-run setup is a one-time operator flow, so grouping into ~4–5 meaningful steps (Identificação, Serviços detectados, Revisão, Administrador) may beat many micro-pages. [EV][S15][S16][INF for Flora]
- **Linear wizard vs task list.** If some setup tasks are optional/deferrable, a task list with "Completed/Incomplete/Cannot start yet" fits better; if configuration is mandatory in dependency order, a linear wizard is simpler and avoids task-list status complexity. USWDS step indicator is explicitly not for conditional or nonlinear flows. [EV][S17][S18][S25][INF]
- **Native HTML validation vs custom errors.** GOV.UK says turn off HTML5 validation (`novalidate`, no `required`) because browser messages are inconsistent and less accessible; WAI notes messages vary by browser/locale and recommends validation on both client and server. Custom error summary/inline messages add JS, but remain the recommended route. [EV][S21][S39]
- **Auto-detection can be wrong or stale.** 3.3.7 has exceptions for no-longer-valid data; a wrong auto-filled host/domain must stay visibly editable and re-detectable, and overwriting operator edits breaks trust. [EV][S1][INF]
- **Badge noise vs clarity.** A badge on every field can clutter the form; show compact provenance badges on auto-detected, suggested and needs-attention fields, while the detailed source sentence stays in hint text; batch detection announcements into one status message instead of per-field alerts. [INF]
- **Overriding SvelteKit focus.** SvelteKit already announces `<title>` and resets focus to `<body>`; forcing focus to the step heading can improve orientation but risks double AT announcements depending on screen reader. Test both modes. [EV][S31][INF][NV]
- **Alert default is assertive.** `ui/alert` defaults to `role="alert"`; reusing it for success/detection could interrupt, so use status for non-urgent updates. [EV][L5][S9]
- **Sticky wizard footer.** A fixed bottom action bar can obscure focused fields on small screens or zoom; 2.4.11 requires scroll-padding or static controls. [EV][S7][INF]
- **Adding Formsnap/Superforms.** It automates `aria-describedby`/`aria-invalid` wiring but adds dependencies and conventions to a codebase currently using plain runes + fetch; a small local `Field` wrapper may be cheaper for a single wizard. [EV][S34][S35][L8][INF]

## Gaps & [NV]

- No primary UX research source on "confidence" or provenance-badge patterns was retrievable (web search output was unusable); section D's labels/behaviour are [INF] anchored in WCAG/GOV.UK/USWDS rules, not validated with operators. [NV]
- No usability testing with Flora operators, no screen-reader walkthrough (NVDA/VoiceOver/TalkBack), no keyboard-only or 200%/400% zoom/reflow test, and no forced-colors/high-contrast check for the future wizard. [NV]
- No wizard route exists yet, so no axe scan or Lighthouse check on it; existing axe runs cover selected existing routes only. [EV][L9][NV]
- Publication dates are not shown on most GOV.UK/USWDS/Svelte pages; all sources were accessed 2026-12-28. WCAG 2.2 was published 2023-10-05. [EV][S1]
- SvelteKit 3.7 route-announcement/focus behaviour is documented [EV][S31] but not yet exercised in a Flora wizard flow. [NV]
- Whether `@axe-core/playwright` 4.14.1 enforces target-size 2.5.8 is unverified; manual target measurement is still needed. [NV]
- The pt-BR provenance strings above are drafts; wording/terminology ("Detectado automaticamente" vs "Preenchido automaticamente", "Editado por você") needs product/UX sign-off. [NV]
- The repo has no `Field` component; adopting shadcn-svelte Field vs a local wrapper is an open implementation choice. [EV][L1][NV]

## Sources

WCAG 2.2 Understanding documents — W3C Recommendation 2023-10-05; accessed 2026-12-28:

- [S1] https://www.w3.org/WAI/WCAG22/Understanding/redundant-entry.html — SC 3.3.7 Redundant Entry (A)
- [S2] https://www.w3.org/WAI/WCAG22/Understanding/error-identification.html — SC 3.3.1 Error Identification (A)
- [S3] https://www.w3.org/WAI/WCAG22/Understanding/error-suggestion.html — SC 3.3.3 Error Suggestion (AA)
- [S4] https://www.w3.org/WAI/WCAG22/Understanding/labels-or-instructions.html — SC 3.3.2 Labels or Instructions (A)
- [S5] https://www.w3.org/WAI/WCAG22/Understanding/identify-input-purpose.html — SC 1.3.5 Identify Input Purpose (AA)
- [S6] https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum.html — SC 3.3.8 Accessible Authentication (Minimum) (AA)
- [S7] https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html — SC 2.4.11 Focus Not Obscured (Minimum) (AA)
- [S8] https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html — SC 2.5.8 Target Size (Minimum) (AA)
- [S9] https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html — SC 4.1.3 Status Messages (AA)
- [S10] https://www.w3.org/WAI/WCAG22/Understanding/consistent-help.html — SC 3.2.6 Consistent Help (A)
- [S11] https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html — SC 1.4.1 Use of Color (A)
- [S12] https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html — SC 1.4.11 Non-text Contrast (AA)
- [S13] https://www.w3.org/WAI/WCAG22/Understanding/focus-visible.html — SC 2.4.7 Focus Visible (AA)
- [S14] https://www.w3.org/WAI/WCAG22/Understanding/error-prevention-legal-financial-data.html — SC 3.3.4 Error Prevention (AA)
- [S38] https://www.w3.org/WAI/WCAG22/Understanding/content-on-hover-or-focus.html — SC 1.4.13 Content on Hover or Focus (AA)
- [S37] https://www.w3.org/WAI/ARIA/apg/patterns/alert/ — WAI-ARIA APG Alert pattern (no publication date shown; accessed 2026-12-28)

WAI tutorials:

- [S28] https://www.w3.org/WAI/tutorials/forms/notifications/ — User Notifications (no date shown; accessed 2026-12-28)
- [S29] https://www.w3.org/WAI/tutorials/forms/instructions/ — Instructions (no date shown; accessed 2026-12-28)
- [S30] https://www.w3.org/WAI/tutorials/forms/ — Forms Tutorial (no date shown; accessed 2026-12-28)
- [S39] https://www.w3.org/WAI/tutorials/forms/validation/ — Validation (no date shown; accessed 2026-12-28)

GOV.UK Design System / Service Manual (no publication date shown; accessed 2026-12-28):

- [S15] https://www.gov.uk/service-manual/design/form-structure — "Start with one thing per page"
- [S16] https://design-system.service.gov.uk/patterns/question-pages/ — Question pages (also links GOV.UK "one thing per page")
- [S17] https://design-system.service.gov.uk/patterns/complete-multiple-tasks/ — Complete multiple tasks
- [S18] https://design-system.service.gov.uk/components/task-list/ — Task list
- [S19] https://design-system.service.gov.uk/components/error-summary/ — Error summary
- [S20] https://design-system.service.gov.uk/components/error-message/ — Error message
- [S21] https://design-system.service.gov.uk/patterns/validation/ — Validation errors
- [S22] https://design-system.service.gov.uk/patterns/check-answers/ — Check answers
- [S23] https://design-system.service.gov.uk/components/summary-list/ — Summary list
- [S24] https://design-system.service.gov.uk/get-started/labels-legends-headings/ — Labels, legends and headings

USWDS (no publication dates except alert changelog entries; accessed 2026-12-28):

- [S25] https://designsystem.digital.gov/components/step-indicator/ — Step indicator (WCAG 2.1 AA test status listed)
- [S26] https://designsystem.digital.gov/components/alert/ — Alert (changelog includes guidance update 2026-08-18)
- [S27] https://designsystem.digital.gov/components/form/ — Form

Svelte 5 / SvelteKit / component libraries (no publication dates shown; accessed 2026-12-28):

- [S31] https://svelte.dev/docs/kit/accessibility — SvelteKit accessibility (route announcements, focus management)
- [S32] https://svelte.dev/docs/svelte/bind — Svelte `bind:` directive (`bind:value`, `bind:checked`, `bind:group`)
- [S33] https://svelte.dev/docs/svelte/compiler-warnings — Svelte compiler accessibility warnings
- [S34] https://www.shadcn-svelte.com/docs/forms — shadcn-svelte Forms (Formsnap + Superforms guide)
- [S35] https://www.shadcn-svelte.com/docs/components/field — shadcn-svelte Field
- [S36] https://bits-ui.com/docs/components/label — Bits UI Label

Local repo evidence (inspected read-only 2026-12-28):

- [L1] `apps/frontend/src/lib/components/ui/` listing — Alert, Badge, Button, Card, Dialog, Dropdown-menu, Input, Label, Scroll-area, Skeleton; no Field/Step/Wizard
- [L2] `apps/frontend/src/routes/(auth)/login/+page.svelte` — bootstrap card (lines ~219–300), error `role="alert"` (line ~351)
- [L3] `apps/frontend/src/lib/components/auth/PasswordGeneratorField.svelte` — `aria-describedby` hint, `role="status" aria-live="polite"`, icons + text
- [L4] `apps/frontend/src/lib/components/auth/PasswordChangeForm.svelte` — `aria-invalid`, `fail()` focus helper, `role="alert"`
- [L5] `apps/frontend/src/lib/components/ui/alert/alert.svelte` — default `role="alert"`
- [L6] `apps/frontend/src/lib/components/rbac/MemberManager.svelte` — `focusSubmitError()` via `tick()`, `tabindex="-1" role="alert"`, `aria-describedby`
- [L7] `apps/frontend/src/lib/utils/a11yAudit.ts` — `WCAG_22_AA_TAGS`
- [L8] `apps/frontend/package.json` — svelte `^5.63.0`, `@sveltejs/kit` `^3.7.0`, bits-ui `^2.24.3`, shadcn-svelte `1.8.2`, `@lucide/svelte` `1.96.0`, Tailwind `^4.3.5`; no formsnap/superforms
- [L9] `apps/frontend/tests/e2e/workspace-password-routes-a11y.e2e.ts` — AxeBuilder with WCAG 2.2 AA tags
- [L10] `apps/frontend/src/lib/i18n/pt-BR.ts` — flat pt-BR string table accessed as `t['key']`
- [L11] `apps/frontend/src/lib/components/ui/button/button.svelte` / `badge/badge.svelte` / `input/input.svelte` — size tokens (`h-8`, `h-7`, `h-6`, `size-8`, badge `h-5`, input `h-8`)
