## Summary

Describe the change and its motivation.

## API and architecture impact

- [ ] Public API changes are intentional and documented
- [ ] No unnecessary coupling to UI frameworks or application code
- [ ] No unrelated refactoring

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo check --all-targets --all-features`
- [ ] `cargo test --lib --tests --all-features`
- [ ] `cargo test --doc`
- [ ] `cargo bench --no-run` (when benchmark targets are affected)
- [ ] Documentation and examples updated where required

## Performance and compatibility

Describe benchmark evidence for performance-sensitive changes and any compatibility impact.
