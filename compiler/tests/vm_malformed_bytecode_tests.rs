use nxl_compiler::vm::{CompiledProgram, BYTECODE_MAGIC, BYTECODE_VERSION};

fn push_u32(buf: &mut Vec<u8>, v: u32) { buf.extend_from_slice(&v.to_le_bytes()); }
fn push_u16(buf: &mut Vec<u8>, v: u16) { buf.extend_from_slice(&v.to_le_bytes()); }
fn push_str(buf: &mut Vec<u8>, s: &str) {
    push_u32(buf, s.len() as u32);
    buf.extend_from_slice(s.as_bytes());
}

fn base_header() -> Vec<u8> {
    let mut b = Vec::new();
    push_u32(&mut b, BYTECODE_MAGIC);
    push_u16(&mut b, BYTECODE_VERSION);
    push_str(&mut b, "main.nxl");
    push_str(&mut b, "main");
    b
}

#[test]
fn malformed_chunk_count_does_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, u32::MAX); // absurd chunk count
    let r = std::panic::catch_unwind(|| CompiledProgram::deserialize(&b));
    assert!(r.is_ok(), "deserialize panicked on malformed chunk_count");
    assert!(r.unwrap().is_err(), "deserialize should reject malformed chunk_count");
}

#[test]
fn malformed_pool_len_does_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, 1); // one chunk
    // chunk: name, arity, local_count, source_name, pool_len
    push_str(&mut b, "main");
    push_u32(&mut b, 0); // arity
    push_u32(&mut b, 0); // local_count
    push_str(&mut b, "main.nxl");
    push_u32(&mut b, u32::MAX); // absurd pool len
    let r = std::panic::catch_unwind(|| CompiledProgram::deserialize(&b));
    assert!(r.is_ok(), "deserialize panicked on malformed pool_len");
    assert!(r.unwrap().is_err(), "deserialize should reject malformed pool_len");
}

#[test]
fn malformed_code_len_does_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, 1); // one chunk
    push_str(&mut b, "main");
    push_u32(&mut b, 0);
    push_u32(&mut b, 0);
    push_str(&mut b, "main.nxl");
    push_u32(&mut b, 0); // pool_len
    push_u32(&mut b, u32::MAX); // absurd code len
    let r = std::panic::catch_unwind(|| CompiledProgram::deserialize(&b));
    assert!(r.is_ok(), "deserialize panicked on malformed code_len");
    assert!(r.unwrap().is_err(), "deserialize should reject malformed code_len");
}

#[test]
fn malformed_local_names_len_does_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, 1);
    push_str(&mut b, "main");
    push_u32(&mut b, 0);
    push_u32(&mut b, 0);
    push_str(&mut b, "main.nxl");
    push_u32(&mut b, 0); // pool_len
    push_u32(&mut b, 0); // code_len
    push_u32(&mut b, u32::MAX); // absurd local_names len
    let r = std::panic::catch_unwind(|| CompiledProgram::deserialize(&b));
    assert!(r.is_ok(), "deserialize panicked on malformed local_names_len");
    assert!(r.unwrap().is_err(), "deserialize should reject malformed local_names_len");
}

#[test]
fn truncated_input_returns_error() {
    let r = CompiledProgram::deserialize(&[0u8, 1, 2]);
    assert!(r.is_err());
}

#[test]
fn malformed_make_closure_capture_count_returns_error_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, 1); // one chunk
    push_str(&mut b, "main");
    push_u32(&mut b, 0); // arity
    push_u32(&mut b, 0); // local_count
    push_str(&mut b, "main.nxl");
    push_u32(&mut b, 0); // pool_len
    push_u32(&mut b, 2); // code_len
    // MakeClosure { name: "f", capture_count: u32::MAX }
    b.push(0x27);
    push_str(&mut b, "f");
    push_u32(&mut b, 100_000);
    // Return
    b.push(0x0A);
    push_u32(&mut b, 0); // local_names_len

    let program = CompiledProgram::deserialize(&b).expect("deserialize should accept well-formed container");
    let r = std::panic::catch_unwind(|| nxl_compiler::vm::execute_program(&program));
    assert!(r.is_ok(), "execute panicked on malformed MakeClosure capture_count");
    let result = r.unwrap();
    assert!(result.is_err(), "execute should reject malformed MakeClosure capture_count");
}

#[test]
fn malformed_call_argc_returns_error_not_panic() {
    let mut b = base_header();
    push_u32(&mut b, 1); // one chunk
    push_str(&mut b, "main");
    push_u32(&mut b, 0);
    push_u32(&mut b, 0);
    push_str(&mut b, "main.nxl");
    push_u32(&mut b, 0); // pool_len
    push_u32(&mut b, 2); // code_len
    // Call { name: "f", argc: u32::MAX }
    b.push(0x22);
    push_str(&mut b, "f");
    push_u32(&mut b, 100_000);
    // Return
    b.push(0x0A);
    push_u32(&mut b, 0); // local_names_len

    let program = CompiledProgram::deserialize(&b).expect("deserialize should accept well-formed container");
    let r = std::panic::catch_unwind(|| nxl_compiler::vm::execute_program(&program));
    assert!(r.is_ok(), "execute panicked on malformed Call argc");
    let result = r.unwrap();
    assert!(result.is_err(), "execute should reject malformed Call argc");
}






