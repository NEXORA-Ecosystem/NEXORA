//! Module 3.1 — B1: NIR architecture and completeness.
//!
//! The NIR is the contract between the compiler front end and the back ends.
//! These tests hold that contract in place:
//!
//! - Every instruction the compiler emits is understood by the verifier.
//!   The verifier's views of an instruction are exhaustive matches, so a new
//!   instruction cannot be added without the verifier learning about it; this
//!   file checks the resulting behaviour rather than the compile-time
//!   guarantee itself.
//! - Nested regions (`If`, `Loop`, `Try`) are part of the IR: the values they
//!   define and use are verified.
//! - Malformed IR is rejected, with the diagnostic naming the defect.
//!
//! The malformed modules here are built by mutating a *valid* module, so the
//! only thing under test is the verifier.

use nxl_compiler::{
    compile_to_nir,
    nir::{BasicBlock, Function, Instruction, Module, Type},
    source::{SourceFile, Span},
};

fn compile_ok(name: &str, source: &str) -> Module {
    compile_to_nir(&SourceFile::new(name, source)).unwrap_or_else(|diagnostic| {
        panic!(
            "{name} should lower, got {}: {}",
            diagnostic.code, diagnostic.message
        )
    })
}

/// The diagnostic a malformed module produces.
fn verify_err(module: &mut Module) -> nxl_compiler::diagnostic::Diagnostic {
    module
        .functions
        .iter_mut()
        .for_each(|function| function.refresh_metadata());
    module.verify().expect_err("malformed IR must be rejected")
}

// ── B1.1: every emitted instruction is understood ────────────────────────────

#[test]
fn b1_a_compiled_module_verifies() {
    // Every instruction the lowerer emits must be understood by the verifier:
    // the module it produces verifies without a diagnostic.
    let module = compile_ok(
        "b1_emitted.nxl",
        r#"
            struct Box<T> { value: T }
            impl Box<T> { fn get() -> T { return self.value } }
            enum Choice { One, Two(Int) }
            interface Greeter { fn greet() -> String; }
            fn work(values: Array<Int>) -> Int {
                let mut total = 0;
                for value in values { total = total + value; }
                while total > 10 { total = total - 1; }
                if total == 0 { total = 1; } else { total = 2; }
                let boxed = Box<Int> { value: total };
                let chosen = Choice.Two(total);
                match chosen { case Two(n) => print(n); case One => print(0); }
                try { throw "x"; } catch e { print(e); }
                let f = fn(x: Int) -> Int { return x + 1; };
                print(f(1));
                return boxed.get();
            }
        "#,
    );
    module
        .verify()
        .expect("every emitted instruction must be understood by the verifier");
}

/// The nested `Loop` instruction of a loop inside a `try`: a loop keeps its
/// nested form when it sits in a handler region.
fn nested_loop_in_try(module: &Module) -> Option<(usize, usize)> {
    module.functions.iter().find_map(|function| {
        function.basic_blocks.iter().find_map(|block| {
            block
                .instructions
                .iter()
                .find_map(|instruction| match instruction {
                    Instruction::Try { body, .. } => body
                        .iter()
                        .position(|inner| matches!(inner, Instruction::Loop { .. }))
                        .map(|index| (index, body.len())),
                    _ => None,
                })
        })
    })
}

// ── B1.2: nested regions are part of the IR ─────────────────────────────────

#[test]
fn b1_a_value_defined_inside_a_branch_is_verified() {
    // The value a branch defines is real IR: using it where it does not
    // dominate is rejected.
    let mut module = compile_ok(
        "b1_branch_value.nxl",
        "if true { print(1); } else { print(2); }",
    );
    // The constant a *branch* defines, not the one in the entry block.
    let branch_value = module.functions[0]
        .basic_blocks
        .iter()
        .filter(|block| block.id != module.functions[0].basic_blocks[0].id)
        .find_map(|block| {
            block
                .instructions
                .iter()
                .find_map(|instruction| match instruction {
                    Instruction::Constant { result, .. } => Some(*result),
                    _ => None,
                })
        })
        .expect("a branch should define a constant");
    let merge = module.functions[0]
        .basic_blocks
        .iter_mut()
        .find(|block| block.id >= 3)
        .expect("the if should create a merge block");
    merge.terminator = nxl_compiler::nir::Terminator::Return {
        value: Some(branch_value),
        span: Span::default(),
    };
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("dominate"),
        "the diagnostic must explain the dominance failure: {}",
        diagnostic.message
    );
}

#[test]
fn b1_a_loop_condition_must_be_produced_by_the_loop() {
    // A loop whose condition comes from nowhere is malformed IR.
    let mut module = compile_ok(
        "b1_loop_condition.nxl",
        "let mut total = 0; try { while total < 3 { total = total + 1; } } catch e { total = 99; }",
    );
    let (index, _) = nested_loop_in_try(&module).expect("the loop should be nested in the try");
    let function = &mut module.functions[0];
    for block in &mut function.basic_blocks {
        for instruction in &mut block.instructions {
            if let Instruction::Try { body, .. } = instruction {
                if let Instruction::Loop { condition, .. } = &mut body[index] {
                    *condition = Some(9999);
                }
            }
        }
    }
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("loop condition"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_a_loop_body_is_verified() {
    // The instructions inside a loop body are IR: a Void constant there is
    // rejected, which was invisible while the body was not flattened.
    let mut module = compile_ok(
        "b1_loop_body.nxl",
        "let mut total = 0; try { while total < 3 { total = total + 1; } } catch e { total = 99; }",
    );
    let (index, _) = nested_loop_in_try(&module).expect("the loop should be nested in the try");
    let function = &mut module.functions[0];
    for block in &mut function.basic_blocks {
        for instruction in &mut block.instructions {
            if let Instruction::Try { body, .. } = instruction {
                if let Instruction::Loop { body, .. } = &mut body[index] {
                    body.push(Instruction::Constant {
                        result: 4242,
                        value: nxl_compiler::nir::Constant::Integer(1),
                        ty: Type::Void,
                        span: Span::default(),
                    });
                }
            }
        }
    }
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("constant"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

// ── B1.3: cross-function references ─────────────────────────────────────────

#[test]
fn b1_a_call_to_an_unknown_function_is_rejected() {
    let mut module = compile_ok("b1_unknown_callee.nxl", "let value = 1;");
    let function = &mut module.functions[0];
    let block = &mut function.basic_blocks[0];
    block.instructions.push(Instruction::Call {
        result: 700,
        callee: "not_a_function".to_owned(),
        arguments: Vec::new(),
        type_arguments: Vec::new(),
        return_type: Type::Int,
        span: Span::default(),
    });
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic
            .message
            .contains("does not name a known function"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_a_call_to_a_declared_function_is_accepted() {
    let module = compile_ok(
        "b1_known_callee.nxl",
        "fn helper() -> Int { return 1; } let value = helper();",
    );
    module
        .verify()
        .expect("a call to a declared function must verify");
}

#[test]
fn b1_a_call_argument_type_must_match_the_signature() {
    let mut module = compile_ok(
        "b1_call_argument.nxl",
        "fn helper(value: Int) -> Int { return value; } let text = \"x\"; let result = helper(1);",
    );
    // The call is in the function that holds the string constant.
    let target = module
        .functions
        .iter()
        .position(|function| {
            function.basic_blocks.iter().any(|block| {
                block.instructions.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::Constant {
                            ty: Type::String,
                            ..
                        }
                    )
                })
            })
        })
        .expect("the program should define a string constant");
    let function = &mut module.functions[target];
    let block = &mut function.basic_blocks[0];
    let string_constant = block
        .instructions
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::Constant { result, ty, .. } if *ty == Type::String => Some(*result),
            _ => None,
        })
        .expect("the program should define a string constant");
    let call = block
        .instructions
        .iter()
        .position(|instruction| matches!(instruction, Instruction::Call { .. }))
        .expect("the program should contain a call");
    if let Instruction::Call { arguments, .. } = &mut block.instructions[call] {
        arguments.clear();
        arguments.push(string_constant);
    }
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("call argument"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_a_foreign_call_must_match_its_abi() {
    let mut module = compile_ok("b1_foreign.nxl", "let value = 1;");
    module
        .foreign_functions
        .push(nxl_compiler::nir::ForeignFunction {
            name: "native_fn".to_owned(),
            symbol: "native_fn".to_owned(),
            library: "libnative".to_owned(),
            parameters: vec![nxl_compiler::nir::FfiType::Int],
            return_type: Some(nxl_compiler::nir::FfiType::Int),
            calling_convention: nxl_compiler::nir::CallingConvention::C,
        });
    let function = &mut module.functions[0];
    let block = &mut function.basic_blocks[0];
    let argument = block
        .instructions
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::Constant {
                result,
                ty: Type::Int,
                ..
            } => Some(*result),
            _ => None,
        })
        .expect("the program should define an integer constant");
    block.instructions.push(Instruction::ForeignCall {
        result: 701,
        callee: "native_fn".to_owned(),
        library: "libnative".to_owned(),
        symbol: "native_fn".to_owned(),
        arguments: vec![argument, argument],
        parameter_types: vec![nxl_compiler::nir::FfiType::Int],
        return_type: Some(nxl_compiler::nir::FfiType::Int),
        calling_convention: nxl_compiler::nir::CallingConvention::C,
        span: Span::default(),
    });
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("ABI"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

// ── B1.4: type contracts ────────────────────────────────────────────────────

#[test]
fn b1_a_parameter_type_must_match_the_function_signature() {
    let mut module = compile_ok(
        "b1_parameter.nxl",
        "fn helper(value: Int) -> Int { return value; }",
    );
    let function = &mut module.functions[0];
    let block = &mut function.basic_blocks[0];
    if let Some(instruction) = block
        .instructions
        .iter_mut()
        .find(|instruction| matches!(instruction, Instruction::Parameter { .. }))
    {
        if let Instruction::Parameter { ty, .. } = instruction {
            *ty = Type::String;
        }
    }
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("parameter"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_an_await_requires_a_task_value() {
    let mut module = compile_ok("b1_await.nxl", "fn nothing() { return; } let value = 1;");
    // The function that holds the integer constant is the one that carries the
    // awaited value.
    let target = module
        .functions
        .iter()
        .position(|function| {
            function.basic_blocks.iter().any(|block| {
                block.instructions.iter().any(|instruction| {
                    matches!(instruction, Instruction::Constant { ty: Type::Int, .. })
                })
            })
        })
        .expect("the program should define an integer constant");
    let function = &mut module.functions[target];
    let block = &mut function.basic_blocks[0];
    // A call to a Void function produces a Void value; awaiting that is not
    // awaiting a task.
    block.instructions.push(Instruction::Call {
        result: 702,
        callee: "nothing".to_owned(),
        arguments: Vec::new(),
        type_arguments: Vec::new(),
        return_type: Type::Void,
        span: Span::default(),
    });
    block.instructions.push(Instruction::AwaitTask {
        result: 703,
        task: 702,
        span: Span::default(),
    });
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("await"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_a_return_value_must_match_the_function_contract() {
    let mut module = compile_ok("b1_return.nxl", "fn helper() -> Int { return 1; }");
    let function = &mut module.functions[0];
    let block = &mut function.basic_blocks[0];
    if let Some(instruction) = block
        .instructions
        .iter_mut()
        .find(|instruction| matches!(instruction, Instruction::Constant { ty: Type::Int, .. }))
    {
        if let Instruction::Constant { ty, .. } = instruction {
            *ty = Type::String;
        }
    }
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
}

// ── B1.5: the module-level contract ─────────────────────────────────────────

#[test]
fn b1_a_module_without_metadata_is_rejected() {
    let mut module = compile_ok("b1_metadata.nxl", "let value = 1;");
    module.metadata.format_version = 0;
    let diagnostic = module.verify().expect_err("a module needs its metadata");
    assert_eq!(diagnostic.code, "NXL3001");
}

#[test]
fn b1_duplicate_declarations_are_rejected() {
    let mut module = compile_ok("b1_duplicate.nxl", "fn helper() -> Int { return 1; }");
    let duplicate = module.functions[0].clone();
    module.functions.push(duplicate);
    let diagnostic = module
        .verify()
        .expect_err("a duplicate function must be rejected");
    assert_eq!(diagnostic.code, "NXL3001");
}

#[test]
fn b1_a_branch_to_a_missing_block_is_rejected() {
    let mut module = compile_ok("b1_branch.nxl", "let value = 1;");
    let function = &mut module.functions[0];
    let block = &mut function.basic_blocks[0];
    block.terminator = nxl_compiler::nir::Terminator::Jump {
        target: 999,
        span: Span::default(),
    };
    let diagnostic = verify_err(&mut module);
    assert_eq!(diagnostic.code, "NXL3001");
    assert!(
        diagnostic.message.contains("missing block"),
        "the diagnostic must name the defect: {}",
        diagnostic.message
    );
}

#[test]
fn b1_an_entry_point_that_does_not_exist_is_rejected() {
    let mut module = compile_ok("b1_entry.nxl", "fn helper() -> Int { return 1; }");
    module.entry_point = Some("not_a_function".to_owned());
    let diagnostic = module.verify().expect_err("the entry point must exist");
    assert_eq!(diagnostic.code, "NXL3001");
}

// ── B1.6: the IR stays a backend contract ───────────────────────────────────

#[test]
fn b1_a_verified_module_still_runs_on_the_vm() {
    // Verification must not change what a program does: the same module that
    // verifies runs.
    let module = compile_ok(
        "b1_runs.nxl",
        r#"
            struct Box<T> { value: T }
            impl Box<T> { fn get() -> T { return self.value } }
            fn main() -> Int {
                let b = Box<Int> { value: 7 };
                print(b.get());
                return 0;
            }
        "#,
    );
    module.verify().expect("the module must verify");
    let output = nxl_compiler::vm::execute(&module)
        .expect("the VM should run a verified module")
        .output;
    assert_eq!(output, vec!["7"]);
}

#[test]
fn b1_the_type_model_carries_the_structural_types_the_framework_needs() {
    // The IR must already be able to describe the value kinds the web and
    // data layers will need: maps for JSON documents, requests, responses and
    // database rows, arrays for result sets, and tuples for composite values.
    // They exist in the type model; only the instructions that produce and
    // consume them are missing (Module 3.1, B1, design section 12.5).
    let module = compile_ok(
        "b1_structural.nxl",
        "fn helper(value: Map<String, Int>) -> Array<Int> { return [1]; }",
    );
    module.verify().expect("the module must verify");
    let signature = module
        .signatures
        .iter()
        .find(|signature| signature.name == "helper")
        .expect("the helper should have a signature");
    assert!(
        matches!(
            signature.parameters.first().map(|(_, ty)| *ty),
            Some(Type::Map(_))
        ),
        "a map parameter must be representable: {:?}",
        signature.parameters
    );
    assert!(
        matches!(signature.return_type, Type::Array(_)),
        "an array result must be representable: {:?}",
        signature.return_type
    );
    let _: Option<&Function> = module
        .functions
        .iter()
        .find(|function| function.name == "helper");
    let _: Option<&BasicBlock> = module.functions[0].basic_blocks.first();
}
