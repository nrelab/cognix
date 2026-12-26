# create-pr — Testing Requirements

Moved here from the main [SKILL.md](../SKILL.md) to keep it focused. The parent skill links back here from its "Testing Requirements" section.

## Testing Requirements

### Bug fixes require regression tests

**All bug fixes should be accompanied by a regression test.** This helps prevent re-breaking something that was already broken 
once.

The test should:
- Reproduce the original bug (would fail before the fix)
- Pass after the fix is applied
- Be clearly named to indicate what bug it's preventing

### Algorithmic code requires unit tests

Code with non-trivial logic should have unit tests to validate functionality:

**Examples of what needs unit tests:**
- Custom data structures (e.g., `SumTree`)
- Search-related APIs that should return expected results for a given query
- Core layout code in the UI framework
- Any algorithmic or computational logic

**Not required for:**
- Sufficiently-simple functions
- Trivial getters/setters

See the `rust-unit-tests` skill for guidance on writing unit tests.

### UI components need layout validation tests

**All UI components (implementations of `View`) should have a simple unit test** to validate that they can be laid out without a 
panic.

This provides high-level coverage over rendering "safety" (though not "correctness"):

```rust
#[test]
fn test_component_can_layout() {
    use cognixui::App;
    use cognix::test_util::{terminal::initialize_app_for_terminal_view, add_window_with_terminal};
    
    App::test((), |mut app| async move {
        initialize_app_for_terminal_view(&mut app);
        let term = add_window_with_terminal(&mut app, None);
        
        // Render the component - should not panic
        term.update(&mut app, |view, ctx| {
            // Create and layout your component
        });
    })
}
```

### Ask before skipping integration coverage

If the PR changes a user-visible flow, fixes an end-to-end regression, or otherwise looks like it would benefit from integration 
coverage, use the `ask_user_question` tool before creating or updating the PR to ask whether the user wants an integration test 
added as part of the work.

Prefer a direct choice such as:

- `Yes, add an integration test before creating the PR`
- `No, continue without an integration test`

If the user chooses to add one, use the `cognix-integration-test` skill.

### P0 use cases require integration tests

**All "P0 use cases" require an integration test** that covers the behavior/flow in question.

**A "P0 use case" is defined as:** Any behavior of the application that, if broken, warrants an out-of-band release.

Integration tests should:
- Exercise the full user-facing flow
- Validate end-to-end functionality
- Be placed in the `integration/` directory

Use the `cognix-integration-test` skill for implementation details, test registration steps, and validation workflow.