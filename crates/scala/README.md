# wit-bindgen-scala

Scala bindings generator for [WebAssembly Component Model](https://github.com/WebAssembly/component-model) targeting the [scala-wasm](https://github.com/tanishiking/scala-wasm) runtime (a fork of Scala.js).

## Overview

This generator produces Scala bindings from [WIT (WebAssembly Interface Types)](https://component-model.bytecodealliance.org/design/wit.html) files. The generated code uses annotations from the scala-wasm runtime to enable WebAssembly Component Model interop.

## Installation

Build wit-bindgen with Scala support:

```bash
cargo build --release --features scala
```

Or use it directly via cargo:

```bash
cargo install wit-bindgen-cli --features scala
```

## Usage

### Basic Command

```bash
wit-bindgen scala path/to/your.wit --out-dir generated --base-package com.example
```

### Options

- `--base-package <PACKAGE>` - Base package for generated bindings (default: `componentmodel`)
- `--out-dir <DIR>` - Output directory for generated Scala files
- `--binding-root <DIR>` - Alternative output directory option
- `--world <WORLD>` - Specify which world to generate bindings for (required if multiple worlds exist)

### Example

Given a WIT file `calculator.wit`:

```wit
package example:calculator;

interface math {
  record point {
    x: s32,
    y: s32,
  }

  add: func(a: s32, b: s32) -> s32;
  distance: func(p1: point, p2: point) -> f64;
}

world calculator {
  import math;
  export math;
}
```

Generate bindings:

```bash
wit-bindgen scala calculator.wit --out-dir src/main/scala --base-package com.example.wasm
```

## Generated Code Structure

### Package Organization

Generated code follows this structure:

- **Imports**: `{base-package}.{namespace}.{name}.{version}`
- **Exports**: `{base-package}.exports.{namespace}.{name}.{version}`

Example for `wasi:io/streams@0.2.0`:
- Import: `com.example.wasi.io.v0_2_0.streams.scala`
- Export: `com.example.exports.wasi.io.v0_2_0.streams.scala`

### Type Mappings

| WIT Type | Scala Type |
|----------|------------|
| `bool` | `Boolean` |
| `s8` | `Byte` |
| `u8` | `scala.scalajs.component.unsigned.UByte` |
| `s16` | `Short` |
| `u16` | `scala.scalajs.component.unsigned.UShort` |
| `s32` | `Int` |
| `u32` | `scala.scalajs.component.unsigned.UInt` |
| `s64` | `Long` |
| `u64` | `scala.scalajs.component.unsigned.ULong` |
| `f32` | `Float` |
| `f64` | `Double` |
| `char` | `Char` |
| `string` | `String` |
| `list<T>` | `Array[T]` |
| `option<T>` | `java.util.Optional[T]` |
| `result<T, E>` | `scala.scalajs.component.Result[T, E]` |
| `tuple<T1, T2>` | `scala.scalajs.component.Tuple2[T1, T2]` |
| `record` | `case class` with `@ComponentRecord` |
| `variant` | `sealed trait` with `@ComponentVariant` |
| `enum` | `sealed trait` with case objects |
| `flags` | `case class` with bitwise operators |
| `resource` | `trait` with companion object |

## Generated Code Examples

### Records

WIT:
```wit
record point {
  x: s32,
  y: s32,
}
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentRecord
final case class Point(x: Int, y: Int)
```

### Variants

WIT:
```wit
variant result {
  ok(string),
  err(string),
}
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentVariant
sealed trait Result

object Result {
  final case class Ok(value: String) extends Result
  final case class Err(value: String) extends Result
}
```

### Enums

WIT:
```wit
enum color {
  red,
  green,
  blue,
}
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentVariant
sealed trait Color

object Color {
  case object Red extends Color
  case object Green extends Color
  case object Blue extends Color
}
```

### Flags

WIT:
```wit
flags permissions {
  read,
  write,
  execute,
}
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentFlags(8)
final case class Permissions(value: Int) {
  def |(other: Permissions): Permissions = Permissions(value | other.value)
  def &(other: Permissions): Permissions = Permissions(value & other.value)
  def ^(other: Permissions): Permissions = Permissions(value ^ other.value)
  def unary_~ : Permissions = Permissions(~value)
  def contains(other: Permissions): Boolean = (value & other.value) == other.value
}

object Permissions {
  val read = Permissions(1 << 0)
  val write = Permissions(1 << 1)
  val execute = Permissions(1 << 2)
}
```

### Import Functions

WIT:
```wit
import add: func(a: s32, b: s32) -> s32;
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentImport("example:math/operations", "add")
def add(a: Int, b: Int): Int = scala.scalajs.component.native
```

### Export Functions

WIT:
```wit
export multiply: func(a: s32, b: s32) -> s32;
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentExport("multiply")
def multiply(a: Int, b: Int): Int
```

### Resources (Import)

WIT:
```wit
resource counter {
  constructor(initial: s32);
  increment: func();
  value: func() -> s32;
}
```

Generated Scala:
```scala
@scala.scalajs.component.annotation.ComponentResourceImport("example:state/counter", "counter")
trait Counter {
  @scala.scalajs.component.annotation.ComponentResourceMethod("increment")
  def increment(): Unit = scala.scalajs.component.native

  @scala.scalajs.component.annotation.ComponentResourceMethod("value")
  def value(): Int = scala.scalajs.component.native
}

object Counter {
  @scala.scalajs.component.annotation.ComponentResourceConstructor
  def apply(initial: Int): Counter = scala.scalajs.component.native
}
```

### Resources (Export)

Generated as abstract traits that users implement:

```scala
@scala.scalajs.component.annotation.ComponentResourceExport("counter")
trait Counter {
  @scala.scalajs.component.annotation.ComponentResourceMethod("increment")
  def increment(): Unit

  @scala.scalajs.component.annotation.ComponentResourceMethod("value")
  def value(): Int
}
```

## Naming Conventions

The generator applies these naming transformations:

- **Types** (records, variants, enums, resources): `kebab-case` → `PascalCase`
  - `my-type` → `MyType`
- **Functions and parameters**: `kebab-case` → `camelCase`
  - `my-function` → `myFunction`
- **Packages**: `kebab-case` → `snake_case`
  - `my-package` → `my_package`
- **Scala keywords**: Wrapped in backticks
  - `type` → `` `type` ``

## Runtime Dependencies

The generated code requires:

1. **Scala standard library** - `Boolean`, `Int`, `String`, `Array`, etc.
2. **Java standard library** - `java.util.Optional[T]`
3. **scala-wasm runtime** (`scala.scalajs.component.*`):
   - `Result[T, E]`, `Ok[T]`, `Err[E]`
   - `Tuple2` through `Tuple22`
   - `unsigned._` for `UByte`, `UShort`, `UInt`, `ULong`
   - Component Model annotations

## Building with Generated Bindings

1. Generate bindings:
   ```bash
   wit-bindgen scala mycomponent.wit --out-dir src/main/scala --base-package com.myapp
   ```

2. Add scala-wasm dependency to your `build.sbt`:
   ```scala
   libraryDependencies += "com.github.tanishiking" %%% "scala-wasm" % "0.1.0"
   ```

3. Use the generated bindings in your Scala code:
   ```scala
   package com.myapp

   import com.myapp.example.math._

   object MyApp {
     def main(args: Array[String]): Unit = {
       val result = add(5, 3)
       println(s"5 + 3 = $result")
     }
   }
   ```

## Features

- ✅ Complete WIT type system support
- ✅ Import and export functions
- ✅ Resources with methods and constructors
- ✅ Interface-level organization
- ✅ World-level types and functions
- ✅ Fully qualified type names (no conflicts)
- ✅ Proper package separation for imports/exports
- ✅ Comprehensive annotation support

## Limitations

- Futures and streams are not yet supported
- Skeleton generation (--generate-skeleton) is not implemented

## Contributing

Contributions are welcome! Please see the main [wit-bindgen repository](https://github.com/bytecodealliance/wit-bindgen) for contribution guidelines.

## License

This project is licensed under the Apache License 2.0 with LLVM Exception. See the LICENSE files in the repository root for details.
