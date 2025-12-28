/// Interface generation for WebAssembly Component Model interfaces.
///
/// Each WIT interface generates one Scala package object containing:
/// - Type definitions (records, variants, enums, flags)
/// - Function declarations (imports/exports)
/// - Resource definitions (imports/exports)
use crate::{ScalaContext, resource};
use std::fmt::Write as _;
use wit_bindgen_core::wit_parser::*;

/// Generate an interface file (import or export).
pub fn render_interface(
    ctx: &mut ScalaContext,
    resolve: &Resolve,
    interface_id: InterfaceId,
    namespace: &str,
    is_import: bool,
) -> String {
    let interface = &resolve.interfaces[interface_id];
    let interface_name = interface.name.as_ref().expect("Interface must have a name");

    // Set current interface context for type qualification
    ctx.set_current_interface(Some(interface_id));

    let package_name = ctx.to_snake_case(interface_name);
    let type_name = ctx.to_pascal_case(interface_name);
    let mut output = String::new();

    // Generate package declaration
    let package_path = get_package_path(ctx, namespace, is_import);
    writeln!(&mut output, "package {}", package_path).unwrap();
    writeln!(&mut output).unwrap();

    // For imports: use package object; for exports: use trait
    if is_import {
        writeln!(&mut output, "package object {} {{", package_name).unwrap();
    } else {
        writeln!(&mut output, "trait {} {{", type_name).unwrap();
    }
    writeln!(&mut output).unwrap();

    // Generate type definitions
    let mut generated_types = Vec::new();
    for (type_name, type_id) in &interface.types {
        let typedef = ctx.render_typedef(resolve, *type_id);
        if !typedef.is_empty() && !typedef.starts_with("//") {
            generated_types.push((type_name.clone(), typedef));
        }
    }

    if !generated_types.is_empty() {
        writeln!(&mut output, "  // Type definitions").unwrap();
        for (_name, typedef) in &generated_types {
            for line in typedef.lines() {
                if line.is_empty() {
                    writeln!(&mut output).unwrap();
                } else {
                    writeln!(&mut output, "  {}", line).unwrap();
                }
            }
            writeln!(&mut output).unwrap();
        }
    }

    // Generate resources (import only - Scala cannot export resources)
    let mut generated_resources = Vec::new();
    for (resource_name, resource_id) in &interface.types {
        let resource_type = &resolve.types[*resource_id];
        if matches!(resource_type.kind, TypeDefKind::Resource) {
            if is_import {
                let resource_code = resource::render_imported_resource(ctx, resolve, *resource_id, namespace);
                generated_resources.push((resource_name.clone(), resource_code));
            } else {
                // Scala cannot export resources
                panic!(
                    "Scala bindings do not support exporting resources. Resource '{}' in interface '{}' cannot be exported.",
                    resource_name,
                    interface_name
                );
            }
        }
    }

    if !generated_resources.is_empty() {
        writeln!(&mut output, "  // Resources").unwrap();
        for (_name, resource_code) in &generated_resources {
            for line in resource_code.lines() {
                if line.is_empty() {
                    writeln!(&mut output).unwrap();
                } else {
                    writeln!(&mut output, "  {}", line).unwrap();
                }
            }
            writeln!(&mut output).unwrap();
        }
    }

    // Generate functions (excluding resource methods which are handled above)
    let mut generated_functions = Vec::new();
    for (func_name, func) in &interface.functions {
        // Skip resource-related functions (they're handled in resource generation)
        if matches!(
            func.kind,
            FunctionKind::Method(_) | FunctionKind::Constructor(_) | FunctionKind::Static(_)
        ) {
            continue;
        }

        let func_code = ctx.render_function(
            resolve,
            func,
            is_import,
            namespace,
        );
        generated_functions.push((func_name.clone(), func_code));
    }

    if !generated_functions.is_empty() {
        writeln!(&mut output, "  // Functions").unwrap();
        for (_name, func_code) in &generated_functions {
            for line in func_code.lines() {
                if line.is_empty() {
                    writeln!(&mut output).unwrap();
                } else {
                    writeln!(&mut output, "  {}", line).unwrap();
                }
            }
            writeln!(&mut output).unwrap();
        }
    }

    writeln!(&mut output, "}}").unwrap();

    output
}

/// Get the package path for an interface.
///
/// For imports: base.package.namespace.name.version
/// For exports: base.package.exports.namespace.name.version
fn get_package_path(ctx: &ScalaContext, namespace: &str, is_import: bool) -> String {
    let mut segments = ctx.base_package_segments();

    if !is_import {
        segments.push("exports".to_string());
    }

    // Parse namespace which might be like "wasi:io/streams@0.2.0"
    // or just "wasi:io/streams"
    let parts: Vec<&str> = namespace.split(':').collect();
    if parts.len() >= 2 {
        let package_part = parts[0];
        let rest = parts[1];

        segments.push(ctx.to_snake_case(package_part));

        // Split by / for package/interface separation
        let path_parts: Vec<&str> = rest.split('/').collect();
        if !path_parts.is_empty() {
            // Add package name
            segments.push(ctx.to_snake_case(path_parts[0]));

            // Check for version (after @)
            if path_parts.len() > 1 {
                let interface_and_version = path_parts[1];
                if let Some(at_pos) = interface_and_version.find('@') {
                    let version = &interface_and_version[at_pos + 1..];
                    // Convert version to snake_case (e.g., "0.2.0" -> "v0_2_0")
                    let version_segment = format!("v{}", version.replace('.', "_"));
                    segments.push(version_segment);
                }
            }
        }
    }

    segments.join(".")
}

/// Get the file path for an interface.
///
/// Returns the relative path where the Scala file should be written.
pub fn get_interface_file_path(
    ctx: &ScalaContext,
    namespace: &str,
    interface_name: &str,
    is_import: bool,
) -> String {
    let mut segments = ctx.base_package_segments();

    if !is_import {
        segments.push("exports".to_string());
    }

    // Parse namespace
    let parts: Vec<&str> = namespace.split(':').collect();
    if parts.len() >= 2 {
        let package_part = parts[0];
        let rest = parts[1];

        segments.push(ctx.to_snake_case(package_part));

        // Split by / for package/interface separation
        let path_parts: Vec<&str> = rest.split('/').collect();
        if !path_parts.is_empty() {
            segments.push(ctx.to_snake_case(path_parts[0]));

            // Check for version
            if path_parts.len() > 1 {
                let interface_and_version = path_parts[1];
                if let Some(at_pos) = interface_and_version.find('@') {
                    let version = &interface_and_version[at_pos + 1..];
                    let version_segment = format!("v{}", version.replace('.', "_"));
                    segments.push(version_segment);
                }
            }
        }
    }

    // Add interface name as file name
    let file_name = format!("{}.scala", ctx.to_snake_case(interface_name));
    let path = segments.join("/");
    format!("{}/{}", path, file_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Opts;

    #[test]
    fn test_get_package_path_import() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_package_path(&ctx, "wasi:io/streams@0.2.0", true);
        assert_eq!(path, "com.example.wasi.io.v0_2_0");
    }

    #[test]
    fn test_get_package_path_import_kebab() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_package_path(&ctx, "scala-wasm:scala-wasm/foo-bar@0.2.0", true);
        assert_eq!(path, "com.example.scala_wasm.scala_wasm.v0_2_0");
    }

    #[test]
    fn test_get_package_path_export() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_package_path(&ctx, "my:app/handler@1.0.0", false);
        assert_eq!(path, "com.example.exports.my.app.v1_0_0");
    }

    #[test]
    fn test_get_interface_file_path_import() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_interface_file_path(&ctx, "wasi:io/streams@0.2.0", "streams", true);
        assert_eq!(path, "com/example/wasi/io/v0_2_0/streams.scala");
    }

    #[test]
    fn test_get_interface_file_path_export() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_interface_file_path(&ctx, "my:app/handler@1.0.0", "handler", false);
        assert_eq!(path, "com/example/exports/my/app/v1_0_0/handler.scala");
    }

    #[test]
    fn test_get_interface_file_path_with_kebab_case() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "com.example".to_string(),
            binding_root: None,
        });

        let path = get_interface_file_path(&ctx, "my-org:my-app/my-handler@1.0.0", "my-handler", true);
        assert_eq!(path, "com/example/my_org/my_app/v1_0_0/my_handler.scala");
    }

    #[test]
    fn test_get_package_path_no_version() {
        let ctx = ScalaContext::new(&Opts {
            base_package: "test".to_string(),
            binding_root: None,
        });

        let path = get_package_path(&ctx, "example:api/basic", true);
        assert_eq!(path, "test.example.api");
    }
}
