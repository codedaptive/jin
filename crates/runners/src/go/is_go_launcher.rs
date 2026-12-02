/// Whether a program's base name may start go through the word it launches (`launched_at`):
/// `env CGO_ENABLED=0 go test ./...`. Any other program (`make test`, `just test`) runs its own target, not go.
pub(super) fn is_go_launcher(name: &str) -> bool {
    name == "env"
}
