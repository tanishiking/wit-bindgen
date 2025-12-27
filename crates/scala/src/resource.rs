/// Resource generation for WebAssembly Component Model resources.
///
/// Resources represent opaque handles to objects that can have methods,
/// constructors, and destructors. This module generates Scala trait-based
/// representations for both imported and exported resources.
use crate::{ScalaContext, annotations, context::{format_docs, format_docs_with_indent}};
use std::fmt::Write as _;
use wit_bindgen_core::wit_parser::*;

/// Generate an imported resource as a Scala trait with companion object.
///
/// Imported resources are defined by the host and accessed from guest code.
/// They have methods marked with `= scala.scalajs.component.native`.
pub fn render_imported_resource(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    resource_id: TypeId,
    namespace: &str,
) -> String {
    let resource = &resolve.types[resource_id];
    let resource_name = resource.name.as_ref().expect("Resource must have a name");
    let scala_name = ctx.to_pascal_case(resource_name);

    let mut output = String::new();

    // Generate scaladoc if docs exist
    let docs = format_docs(&resource.docs);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    // Generate the trait with annotation
    writeln!(
        &mut output,
        "{}",
        annotations::component_resource_import(namespace, resource_name)
    )
    .unwrap();
    writeln!(&mut output, "trait {} {{", scala_name).unwrap();

    // Collect instance methods
    if let TypeOwner::Interface(iface_id) = resource.owner {
        let iface = &resolve.interfaces[iface_id];

        for (_func_key, func) in &iface.functions {
            if let FunctionKind::Method(method_resource_id) = func.kind {
                if method_resource_id == resource_id {
                    let method = render_resource_method(ctx, resolve, &func.name, func);
                    write!(&mut output, "{}", method).unwrap();
                }
            }
        }
    }

    writeln!(&mut output, "}}").unwrap();

    // Generate companion object for static methods and constructor
    writeln!(&mut output, "object {} {{", scala_name).unwrap();

    // Check for constructor and static methods
    if let TypeOwner::Interface(iface_id) = resource.owner {
        let iface = &resolve.interfaces[iface_id];

        for (_func_key, func) in &iface.functions {
            match func.kind {
                FunctionKind::Constructor(ctor_resource_id) if ctor_resource_id == resource_id => {
                    let ctor = render_resource_constructor(ctx, resolve, &scala_name, func);
                    write!(&mut output, "{}", ctor).unwrap();
                }
                FunctionKind::Static(static_resource_id) if static_resource_id == resource_id => {
                    let static_method =
                        render_resource_static_method(ctx, resolve, &func.name, func);
                    write!(&mut output, "{}", static_method).unwrap();
                }
                _ => {}
            }
        }
    }

    writeln!(&mut output, "}}").unwrap();

    output
}

/// Generate an exported resource as a Scala trait for user implementation.
///
/// Exported resources are defined by guest code and accessed by the host.
/// They are abstract traits that users must implement.
pub fn render_exported_resource(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    resource_id: TypeId,
    wit_resource_name: &str,
) -> String {
    let resource = &resolve.types[resource_id];
    let resource_name = resource.name.as_ref().expect("Resource must have a name");
    let scala_name = ctx.to_pascal_case(resource_name);

    let mut output = String::new();

    // Generate scaladoc if docs exist
    let docs = format_docs(&resource.docs);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    // Generate the abstract trait with annotation
    writeln!(
        &mut output,
        "{}",
        annotations::component_resource_export(wit_resource_name)
    )
    .unwrap();
    writeln!(&mut output, "trait {} {{", scala_name).unwrap();

    // Collect instance methods (abstract, no implementation)
    if let TypeOwner::Interface(iface_id) = resource.owner {
        let iface = &resolve.interfaces[iface_id];

        for (_func_key, func) in &iface.functions {
            if let FunctionKind::Method(method_resource_id) = func.kind {
                if method_resource_id == resource_id {
                    let method = render_exported_resource_method(ctx, resolve, &func.name, func);
                    write!(&mut output, "{}", method).unwrap();
                }
            }
        }
    }

    writeln!(&mut output, "}}").unwrap();

    // Generate companion object for static methods and constructor
    writeln!(&mut output, "object {} {{", scala_name).unwrap();

    // Check for constructor and static methods (abstract, no implementation)
    if let TypeOwner::Interface(iface_id) = resource.owner {
        let iface = &resolve.interfaces[iface_id];

        for (_func_key, func) in &iface.functions {
            match func.kind {
                FunctionKind::Constructor(ctor_resource_id) if ctor_resource_id == resource_id => {
                    let ctor =
                        render_exported_resource_constructor(ctx, resolve, &scala_name, func);
                    write!(&mut output, "{}", ctor).unwrap();
                }
                FunctionKind::Static(static_resource_id) if static_resource_id == resource_id => {
                    let static_method =
                        render_exported_resource_static_method(ctx, resolve, &func.name, func);
                    write!(&mut output, "{}", static_method).unwrap();
                }
                _ => {}
            }
        }
    }

    writeln!(&mut output, "}}").unwrap();

    output
}

/// Render an imported resource instance method.
fn render_resource_method(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    wit_name: &str,
    func: &Function,
) -> String {
    let method_name = ctx.to_camel_case(wit_name);
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for trait body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_method(wit_name)
    )
    .unwrap();
    write!(&mut output, "  def {}(", method_name).unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    // Render return type
    if let Some(ret_ty) = &func.result {
        let scala_ret = ctx.render_type(resolve, ret_ty);
        write!(&mut output, ": {}", scala_ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    write!(&mut output, " = {}", annotations::native_marker()).unwrap();

    output
}

/// Render an exported resource instance method (abstract).
fn render_exported_resource_method(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    wit_name: &str,
    func: &Function,
) -> String {
    let method_name = ctx.to_camel_case(wit_name);
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for trait body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_method(wit_name)
    )
    .unwrap();
    write!(&mut output, "  def {}(", method_name).unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    // Render return type
    if let Some(ret_ty) = &func.result {
        let scala_ret = ctx.render_type(resolve, ret_ty);
        write!(&mut output, ": {}", scala_ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    output
}

/// Render an imported resource constructor.
fn render_resource_constructor(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    scala_name: &str,
    func: &Function,
) -> String {
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for companion object body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_constructor()
    )
    .unwrap();
    write!(&mut output, "  def apply(").unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();
    write!(&mut output, ": {}", scala_name).unwrap();
    write!(&mut output, " = {}", annotations::native_marker()).unwrap();

    output
}

/// Render an exported resource constructor (abstract).
fn render_exported_resource_constructor(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    scala_name: &str,
    func: &Function,
) -> String {
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for companion object body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_constructor()
    )
    .unwrap();
    write!(&mut output, "  def apply(").unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();
    write!(&mut output, ": {}", scala_name).unwrap();

    output
}

/// Render an imported resource static method.
fn render_resource_static_method(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    wit_name: &str,
    func: &Function,
) -> String {
    let method_name = ctx.to_camel_case(wit_name);
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for companion object body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_static_method(wit_name)
    )
    .unwrap();
    write!(&mut output, "  def {}(", method_name).unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    // Render return type
    if let Some(ret_ty) = &func.result {
        let scala_ret = ctx.render_type(resolve, ret_ty);
        write!(&mut output, ": {}", scala_ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    write!(&mut output, " = {}", annotations::native_marker()).unwrap();

    output
}

/// Render an exported resource static method (abstract).
fn render_exported_resource_static_method(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    wit_name: &str,
    func: &Function,
) -> String {
    let method_name = ctx.to_camel_case(wit_name);
    let mut output = String::new();

    // Generate scaladoc if docs exist (with 2-space indentation for companion object body)
    let docs = format_docs_with_indent(&func.docs, 2);
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(
        &mut output,
        "  {}",
        annotations::component_resource_static_method(wit_name)
    )
    .unwrap();
    write!(&mut output, "  def {}(", method_name).unwrap();

    // Render parameters
    for (i, (param_name, param_ty)) in func.params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        let scala_param = ctx.to_camel_case(param_name);
        let scala_type = ctx.render_type(resolve, param_ty);
        write!(&mut output, "{}: {}", scala_param, scala_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    // Render return type
    if let Some(ret_ty) = &func.result {
        let scala_ret = ctx.render_type(resolve, ret_ty);
        write!(&mut output, ": {}", scala_ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Opts;

    #[test]
    fn test_render_resource_method() {
        let mut ctx = ScalaContext::new(&Opts {
            base_package: "test".to_string(),
            binding_root: None,
        });

        let mut resolve = Resolve::default();
        let dummy_resource_id = resolve.types.alloc(TypeDef {
            name: Some("DummyResource".to_string()),
            kind: TypeDefKind::Resource,
            owner: TypeOwner::None,
            docs: Default::default(),
            stability: Default::default(),
        });

        let func = Function {
            name: "read".to_string(),
            kind: FunctionKind::Method(dummy_resource_id),
            params: vec![("length".to_string(), Type::U32)],
            result: Some(Type::Bool),
            docs: Default::default(),
            stability: Default::default(),
        };

        let result = render_resource_method(&mut ctx, &resolve, "read", &func);

        assert!(
            result
                .contains("@scala.scalajs.component.annotation.ComponentResourceMethod(\"read\")")
        );
        assert!(result.contains("def read("));
        assert!(result.contains("length: scala.scalajs.component.unsigned.UInt"));
        assert!(result.contains("): Boolean"));
        assert!(result.contains("= scala.scalajs.component.native"));
    }

    #[test]
    fn test_render_resource_constructor() {
        let mut ctx = ScalaContext::new(&Opts {
            base_package: "test".to_string(),
            binding_root: None,
        });

        let mut resolve = Resolve::default();
        let dummy_resource_id = resolve.types.alloc(TypeDef {
            name: Some("Counter".to_string()),
            kind: TypeDefKind::Resource,
            owner: TypeOwner::None,
            docs: Default::default(),
            stability: Default::default(),
        });

        let func = Function {
            name: "constructor".to_string(),
            kind: FunctionKind::Constructor(dummy_resource_id),
            params: vec![("initial".to_string(), Type::S32)],
            result: None,
            docs: Default::default(),
            stability: Default::default(),
        };

        let result = render_resource_constructor(&mut ctx, &resolve, "Counter", &func);

        assert!(
            result.contains("@scala.scalajs.component.annotation.ComponentResourceConstructor")
        );
        assert!(result.contains("def apply("));
        assert!(result.contains("initial: Int"));
        assert!(result.contains("): Counter"));
        assert!(result.contains("= scala.scalajs.component.native"));
    }

    #[test]
    fn test_render_exported_resource_method() {
        let mut ctx = ScalaContext::new(&Opts {
            base_package: "test".to_string(),
            binding_root: None,
        });

        let mut resolve = Resolve::default();
        let dummy_resource_id = resolve.types.alloc(TypeDef {
            name: Some("Counter".to_string()),
            kind: TypeDefKind::Resource,
            owner: TypeOwner::None,
            docs: Default::default(),
            stability: Default::default(),
        });

        let func = Function {
            name: "increment".to_string(),
            kind: FunctionKind::Method(dummy_resource_id),
            params: vec![],
            result: None,
            docs: Default::default(),
            stability: Default::default(),
        };

        let result = render_exported_resource_method(&mut ctx, &resolve, "increment", &func);

        assert!(result.contains(
            "@scala.scalajs.component.annotation.ComponentResourceMethod(\"increment\")"
        ));
        assert!(result.contains("def increment()"));
        assert!(result.contains("): Unit"));
        assert!(!result.contains("native")); // Export methods don't have native marker
    }
}
