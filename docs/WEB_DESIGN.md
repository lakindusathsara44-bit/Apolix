# Apolix Web — Design Proposal

**Status:** future design proposal; not implemented in the compiler or runtime.

Apolix is intended to grow beyond general-purpose application code. A future Web profile may let developers describe browser interfaces using Apolix syntax and compile those descriptions into standards-based HTML, CSS, and JavaScript assets.

## Design goals

- Author page structure with readable, nested Apolix declarations.
- Define styles using typed properties and reusable style definitions.
- Add browser behavior through explicit event handlers.
- Support responsive layouts and accessibility semantics.
- Generate ordinary HTML, CSS, and JavaScript so output can be hosted on static hosting services.
- Keep browser APIs and unsafe operations behind explicit, documented capabilities.

## Illustrative syntax (not valid in current Apolix v0.1)

```apxl
project "MyWebsite"

begin
    page "Home"
        title "Welcome to Apolix"
        heading "Hello World"
        paragraph "My first Apolix website"

        button "Click Me"
            color "#008cff"
        endbutton
    endpage
finish
```

This is a direction-setting sketch only. The current lexer/parser do not yet recognize `page`, `heading`, `paragraph`, `button`, `endpage`, or `color` as Web constructs.

## Proposed architecture

1. **Web syntax and AST:** represent documents, elements, attributes, styles, and event declarations as dedicated AST nodes rather than treating HTML as arbitrary strings.
2. **Validation:** check element nesting, attribute names, property types, event signatures, and accessibility requirements.
3. **Web intermediate representation:** normalize the UI tree independently of any output target.
4. **Static renderer:** emit HTML and CSS first. Keep generated output deterministic and escape text and attribute values correctly.
5. **Browser runtime:** add a small, optional JavaScript runtime only for interactive behavior; static pages should not need it.
6. **Developer tooling:** add a web build command, local preview server, source maps, and diagnostics.

## Suggested future CLI

- `apolix build --target web`
- `apolix dev --target web`
- `apolix check --target web`

These commands are proposals, not available CLI features.

## Security and compatibility

- Escape text and attributes by context; never concatenate untrusted content into executable JavaScript.
- Avoid implicit execution of inline scripts.
- Use a strict content-security policy in preview/deployment templates.
- Provide semantic HTML elements and keyboard-accessible controls.
- Treat browser capabilities, network access, storage, and DOM access as explicit runtime permissions.

## Delivery stages

- Web syntax and AST design.
- Static HTML/CSS generation.
- Layout and styling system.
- Events and browser runtime.
- Responsive components and accessibility checks.
- Build, preview, and deployment tooling.

The Web profile should be built after the core parser, semantic analysis, and a minimal execution pipeline have stable contracts.
