/// Helper functions for generating Scala Component Model annotations.
///
/// This module provides utilities for creating annotations that bridge
/// Scala code with the WebAssembly Component Model via scala-wasm runtime.
use std::fmt::Write as _;

/// Generate @ComponentImport annotation for importing functions.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentImport("wasi:io/streams@0.2.0", "read")
/// def read(stream: InputStream, len: Long): scala.scalajs.component.Result[Array[Byte], StreamError] = scala.scalajs.component.native
/// ```
pub fn component_import(namespace: &str, name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentImport(\"{}\", \"{}\")",
        namespace, name
    )
}

/// Generate @ComponentExport annotation for exporting functions.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentExport("handle-request")
/// def handleRequest(req: Request): Response
/// ```
pub fn component_export(name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentExport(\"{}\")",
        name
    )
}

/// Generate @ComponentRecord annotation for record types.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentRecord
/// final case class Point(x: Int, y: Int)
/// ```
pub fn component_record() -> &'static str {
    "@scala.scalajs.component.annotation.ComponentRecord"
}

/// Generate @ComponentVariant annotation for variant and enum types.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentVariant
/// sealed trait Result
/// object Result {
///   final case class Ok(value: String) extends Result
///   final case class Err(value: String) extends Result
/// }
/// ```
pub fn component_variant() -> &'static str {
    "@scala.scalajs.component.annotation.ComponentVariant"
}

/// Generate @ComponentFlags annotation for flags types.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentFlags(8)
/// final case class Permissions(value: Int) { ... }
/// ```
pub fn component_flags(num_flags: usize) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentFlags({})",
        num_flags
    )
}

/// Generate @ComponentResourceImport annotation for importing resource types.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentResourceImport("wasi:io/streams@0.2.0", "input-stream")
/// trait InputStream {
///   @ComponentResourceMethod("read")
///   def read(len: Long): scala.scalajs.component.Result[Array[Byte], StreamError] = scala.scalajs.component.native
/// }
/// ```
pub fn component_resource_import(namespace: &str, name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentResourceImport(\"{}\", \"{}\")",
        namespace, name
    )
}

/// Generate @ComponentResourceExport annotation for exporting resource types.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentResourceExport("counter")
/// trait Counter {
///   @ComponentResourceMethod("increment")
///   def increment(): Unit
/// }
/// ```
pub fn component_resource_export(name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentResourceExport(\"{}\")",
        name
    )
}

/// Generate @ComponentResourceConstructor annotation for resource constructors.
///
/// # Example
/// ```scala
/// object InputStream {
///   @scala.scalajs.component.annotation.ComponentResourceConstructor
///   def apply(): InputStream = scala.scalajs.component.native
/// }
/// ```
pub fn component_resource_constructor() -> &'static str {
    "@scala.scalajs.component.annotation.ComponentResourceConstructor"
}

/// Generate @ComponentResourceMethod annotation for resource instance methods.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentResourceMethod("read")
/// def read(len: Long): scala.scalajs.component.Result[Array[Byte], StreamError] = scala.scalajs.component.native
/// ```
pub fn component_resource_method(name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentResourceMethod(\"{}\")",
        name
    )
}

/// Generate @ComponentResourceStaticMethod annotation for resource static methods.
///
/// # Example
/// ```scala
/// object InputStream {
///   @scala.scalajs.component.annotation.ComponentResourceStaticMethod("merge")
///   def merge(a: InputStream, b: InputStream): InputStream = scala.scalajs.component.native
/// }
/// ```
pub fn component_resource_static_method(name: &str) -> String {
    format!(
        "@scala.scalajs.component.annotation.ComponentResourceStaticMethod(\"{}\")",
        name
    )
}

/// Generate the `= scala.scalajs.component.native` marker for imported functions.
///
/// This indicates that the function implementation is provided by the runtime.
pub fn native_marker() -> &'static str {
    "scala.scalajs.component.native"
}

/// Generate a complete import function signature with annotation.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentImport("wasi:io/streams@0.2.0", "read")
/// def read(stream: InputStream, len: Long): scala.scalajs.component.Result[Array[Byte], StreamError] = scala.scalajs.component.native
/// ```
pub fn import_function(
    namespace: &str,
    wit_name: &str,
    scala_name: &str,
    params: &[(String, String)], // (name, type)
    return_type: Option<&str>,
    docs: &str,
) -> String {
    let mut output = String::new();

    // Add scaladoc if present
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(&mut output, "{}", component_import(namespace, wit_name)).unwrap();
    write!(&mut output, "def {}(", scala_name).unwrap();

    for (i, (param_name, param_type)) in params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        write!(&mut output, "{}: {}", param_name, param_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    if let Some(ret) = return_type {
        write!(&mut output, ": {}", ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    writeln!(&mut output, " = {}", native_marker()).unwrap();

    output
}

/// Generate a complete export function signature with annotation.
///
/// # Example
/// ```scala
/// @scala.scalajs.component.annotation.ComponentExport("handle-request")
/// def handleRequest(req: Request): Response
/// ```
pub fn export_function(
    wit_name: &str,
    scala_name: &str,
    params: &[(String, String)], // (name, type)
    return_type: Option<&str>,
    docs: &str,
) -> String {
    let mut output = String::new();

    // Add scaladoc if present
    if !docs.is_empty() {
        write!(&mut output, "{}", docs).unwrap();
    }

    writeln!(&mut output, "{}", component_export(wit_name)).unwrap();
    write!(&mut output, "def {}(", scala_name).unwrap();

    for (i, (param_name, param_type)) in params.iter().enumerate() {
        if i > 0 {
            write!(&mut output, ", ").unwrap();
        }
        write!(&mut output, "{}: {}", param_name, param_type).unwrap();
    }

    write!(&mut output, ")").unwrap();

    if let Some(ret) = return_type {
        write!(&mut output, ": {}", ret).unwrap();
    } else {
        write!(&mut output, ": Unit").unwrap();
    }

    writeln!(&mut output).unwrap();

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_component_import() {
        assert_eq!(
            component_import("wasi:io/streams@0.2.0", "read"),
            "@scala.scalajs.component.annotation.ComponentImport(\"wasi:io/streams@0.2.0\", \"read\")"
        );
    }

    #[test]
    fn test_component_export() {
        assert_eq!(
            component_export("handle-request"),
            "@scala.scalajs.component.annotation.ComponentExport(\"handle-request\")"
        );
    }

    #[test]
    fn test_component_record() {
        assert_eq!(
            component_record(),
            "@scala.scalajs.component.annotation.ComponentRecord"
        );
    }

    #[test]
    fn test_component_variant() {
        assert_eq!(
            component_variant(),
            "@scala.scalajs.component.annotation.ComponentVariant"
        );
    }

    #[test]
    fn test_component_flags() {
        assert_eq!(
            component_flags(8),
            "@scala.scalajs.component.annotation.ComponentFlags(8)"
        );
    }

    #[test]
    fn test_component_resource_import() {
        assert_eq!(
            component_resource_import("wasi:io/streams@0.2.0", "input-stream"),
            "@scala.scalajs.component.annotation.ComponentResourceImport(\"wasi:io/streams@0.2.0\", \"input-stream\")"
        );
    }

    #[test]
    fn test_component_resource_export() {
        assert_eq!(
            component_resource_export("counter"),
            "@scala.scalajs.component.annotation.ComponentResourceExport(\"counter\")"
        );
    }

    #[test]
    fn test_component_resource_method() {
        assert_eq!(
            component_resource_method("read"),
            "@scala.scalajs.component.annotation.ComponentResourceMethod(\"read\")"
        );
    }

    #[test]
    fn test_component_resource_static_method() {
        assert_eq!(
            component_resource_static_method("merge"),
            "@scala.scalajs.component.annotation.ComponentResourceStaticMethod(\"merge\")"
        );
    }

    #[test]
    fn test_import_function() {
        let result = import_function(
            "wasi:io/streams@0.2.0",
            "read",
            "read",
            &[
                ("stream".to_string(), "InputStream".to_string()),
                ("len".to_string(), "Long".to_string()),
            ],
            Some("scala.scalajs.component.Result[Array[Byte], StreamError]"),
            "",
        );

        assert!(result.contains("@scala.scalajs.component.annotation.ComponentImport(\"wasi:io/streams@0.2.0\", \"read\")"));
        assert!(result.contains("def read(stream: InputStream, len: Long): scala.scalajs.component.Result[Array[Byte], StreamError] = scala.scalajs.component.native"));
    }

    #[test]
    fn test_export_function() {
        let result = export_function(
            "handle-request",
            "handleRequest",
            &[("req".to_string(), "Request".to_string())],
            Some("Response"),
            "",
        );

        assert!(
            result.contains(
                "@scala.scalajs.component.annotation.ComponentExport(\"handle-request\")"
            )
        );
        assert!(result.contains("def handleRequest(req: Request): Response"));
        assert!(!result.contains("native")); // Export functions don't have native marker
    }
}
