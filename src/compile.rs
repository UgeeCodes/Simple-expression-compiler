pub fn compile(input: String) -> String {
    format!("mov rax, {}", input.trim()) // Generates x86-64 assembly
}
