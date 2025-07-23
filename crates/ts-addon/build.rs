// Gera metadados de plataforma e garante recompilação quando mudar.
fn main() {
    napi_build::setup(); // ← chamada obrigatória segundo docs napi-rs
}
