use std::collections::HashSet;

use crate::generator::RustGenerator;
use crate::options::RustOptions;

fn generate_from_xdr(xdr: &str) -> String {
    generate_from_xdr_with_options(
        xdr,
        RustOptions {
            custom_default_impl: HashSet::new(),
            custom_str_impl: HashSet::new(),
            no_display_fromstr: HashSet::new(),
        },
    )
}

fn generate_from_xdr_with_options(xdr: &str, options: RustOptions) -> String {
    let spec = xdr_parser::parser::parse(xdr).unwrap();
    let generator = RustGenerator::new(&spec, options);
    let mut output = String::new();
    let module_file = std::path::Path::new("generated.rs");
    let output_dir = std::path::Path::new("generated");
    generator
        .generate_files(&spec, module_file, output_dir, |_, contents| {
            output.push_str(contents);
            Ok(())
        })
        .unwrap();
    output
}

/// Generates and returns the `const` module — the module file and every
/// per-definition file under it, concatenated — since that is where the const
/// forms live.
fn generate_const_from_xdr(xdr: &str) -> String {
    let spec = xdr_parser::parser::parse(xdr).unwrap();
    let options = RustOptions {
        custom_default_impl: HashSet::new(),
        custom_str_impl: HashSet::new(),
        no_display_fromstr: HashSet::new(),
    };
    let generator = RustGenerator::new(&spec, options);
    let mut output = String::new();
    let module_file = std::path::Path::new("generated.rs");
    let output_dir = std::path::Path::new("generated");
    generator
        .generate_files(&spec, module_file, output_dir, |path, contents| {
            // The const module is `generated/const.rs`, and the file of each
            // definition module that has const content sits under
            // `generated/const/`. Everything else is the owned form.
            if path == output_dir.join("const.rs") || path.starts_with(output_dir.join("const")) {
                output.push_str(contents);
                output.push('\n');
            }
            Ok(())
        })
        .unwrap();
    output
}

fn assert_contains(output: &str, expected: &str) {
    assert!(
        output.contains(expected),
        "expected output to contain:\n{expected}\n\nfull output:\n{output}"
    );
}

fn assert_not_contains(output: &str, unexpected: &str) {
    assert!(
        !output.contains(unexpected),
        "expected output not to contain:\n{unexpected}\n\nfull output:\n{output}"
    );
}

#[test]
fn test_ifdef_generates_cfg_on_struct() {
    let output = generate_from_xdr(
        r"
        #ifdef FEATURE_X
        struct Foo { int x; };
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Foo {"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
impl ReadXdr for Foo {"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
impl WriteXdr for Foo {"#,
    );
}

#[test]
fn test_ifdef_else_generates_both_cfgs() {
    let output = generate_from_xdr(
        r"
        #ifdef FEATURE_X
        struct Foo { int x; };
        #else
        struct Bar { int y; };
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Foo {"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(not(feature = "feature_x"))]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Bar {"#,
    );
}

#[test]
fn test_ifdef_same_name_both_branches() {
    let output = generate_from_xdr(
        r"
        #ifdef FEATURE_X
        struct Foo { int x; };
        #else
        struct Foo { int y; };
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Foo {
    pub x: i32,
}"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(not(feature = "feature_x"))]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Foo {
    pub y: i32,
}"#,
    );
    // Same name in both branches: TypeVariant entry has no per-branch cfg,
    // but the whole type enum API is behind the `type_enum` feature.
    assert_contains(
        &output,
        "#[cfg(feature = \"type_enum\")]\n#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]",
    );
}

#[test]
fn test_ifdef_inline_enum_member_cfg() {
    let output = generate_from_xdr(
        r"
        enum Color {
            RED = 0,
            #ifdef FEATURE_X
            GREEN = 1
            #endif
        };
    ",
    );
    assert_contains(
        &output,
        r#"pub enum Color {
    #[cfg_attr(feature = "alloc", default)]
    Red = 0,
    #[cfg(feature = "feature_x")]
    Green = 1,
}"#,
    );
    assert_contains(
        &output,
        r#"let e = match i {
            0 => Color::Red,
            #[cfg(feature = "feature_x")]
            1 => Color::Green,
            #[allow(unreachable_patterns)]
            _ => return Err(Error::Invalid),
        };"#,
    );
}

#[test]
fn test_ifdef_generates_cfg_on_const() {
    let output = generate_from_xdr(
        r"
        #ifdef FEATURE_X
        const MAX_SIZE = 100;
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
pub const MAX_SIZE: u32 = 100;"#,
    );
}

#[test]
fn test_const_form_for_both_ifdef_branches() {
    // Foo holds heap data only in the FEATURE_X branch. Both branches get a
    // const form, each gated like its definition, so the name resolves under
    // every cfg; the heap-free branch mirrors the owned fields.
    let output = generate_const_from_xdr(
        r"
        #ifdef FEATURE_X
        struct Foo { string s<10>; };
        #else
        struct Foo { int y; };
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct Foo {
    pub s: StringM<10>,
}"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(not(feature = "feature_x"))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct Foo {
    pub y: i32,
}"#,
    );
}

#[test]
fn test_const_form_for_both_ifdef_branches_typedef() {
    let output = generate_const_from_xdr(
        r"
        #ifdef FEATURE_X
        typedef string Foo<10>;
        #else
        typedef opaque Foo[4];
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct Foo(pub StringM<10>);"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(not(feature = "feature_x"))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct Foo(pub [u8; 4]);"#,
    );
}

#[test]
fn test_const_form_for_both_ifdef_branches_union() {
    let output = generate_const_from_xdr(
        r"
        #ifdef FEATURE_X
        union Foo switch (int v) { case 0: string s<10>; };
        #else
        union Foo switch (int v) { case 0: int y; };
        #endif
    ",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "feature_x")]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[allow(clippy::large_enum_variant)]
pub enum Foo {
    #[cfg(feature = "feature_x")]
    V0(StringM<10>),
}"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(not(feature = "feature_x"))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[allow(clippy::large_enum_variant)]
pub enum Foo {
    #[cfg(not(feature = "feature_x"))]
    V0(i32),
}"#,
    );
}

#[test]
fn test_const_form_when_only_a_cfg_gated_arm_borrows() {
    // The union's only heap sits behind a cfg-gated arm. The const form is
    // emitted unconditionally with the arm gated inside it, so the arm's
    // payload is the borrowing StringM wherever the cfg turns it on.
    let output = generate_const_from_xdr(
        r"
        union Foo switch (int v) {
            case 0: int y;
            #ifdef FEATURE_X
            case 1: string s<10>;
            #endif
        };
    ",
    );
    assert_contains(
        &output,
        r#"pub enum Foo {
    V0(i32),
    #[cfg(feature = "feature_x")]
    V1(StringM<10>),
}"#,
    );
}

#[test]
fn test_cfg_gated_heap_gets_a_const_form() {
    // Exec borrows only via its cfg-gated arm, so types holding an Exec name
    // the const module's Exec in that position under every cfg. Leaving the
    // owned Exec there would not compile with the feature on: serializing it
    // reaches a Vec-backed StringM from a const fn.
    let output = generate_const_from_xdr(
        r"
        union Exec switch (int type)
        {
        case 0:
            void;
        #ifdef FEATURE_X
        case 1:
            string tag<64>;
        #endif
        };
        struct OnlyExec { Exec exec; int n; };
        struct Parent { Exec exec; string label<32>; };
    ",
    );
    assert_contains(
        &output,
        r#"#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct Parent {
    pub exec: Exec,
    pub label: StringM<32>,
}"#,
    );
    assert_contains(
        &output,
        r#"#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
pub struct OnlyExec {
    pub exec: Exec,
    pub n: i32,
}"#,
    );
}

#[test]
fn test_no_const_form_for_heap_free_types() {
    // A type with no heap under any cfg gets no borrowing form of its own,
    // since there is nothing for it to borrow. The const module re-exports the
    // owned type under the same name instead, so the name still resolves
    // there.
    let output = generate_const_from_xdr(
        r"
        struct Flat { int a; opaque b[4]; };
    ",
    );
    assert_not_contains(&output, "pub struct Flat {");
    assert_contains(&output, "pub use super::Flat;");
}

#[test]
fn test_inline_fixed_opaque_serializes_as_hex() {
    // Fixed length opaque declared inline is a plain byte array, so its
    // field or arm gets the adapter that writes it as hex.
    let output = generate_from_xdr(
        r"
        struct Foo { opaque b[4]; };
        union Bar switch (int v) { case 0: opaque c[16]; };
    ",
    );
    assert_contains(
        &output,
        r#"    #[cfg_attr(
        all(feature = "serde", feature = "alloc"),
        serde_as(as = "ArrayOrHex")
    )]
    pub b: [u8; 4],"#,
    );
    assert_contains(
        &output,
        r#"    V0(
        #[cfg_attr(
            all(feature = "serde", feature = "alloc"),
            serde_as(as = "ArrayOrHex")
        )]
        [u8; 16],
    ),"#,
    );
}

#[test]
fn test_typedef_fixed_opaque_serializes_through_display() {
    // A typedef of fixed length opaque is a newtype with its own hex
    // Display/FromStr, so it gets no serde_as adapter, and neither do fields
    // of that type.
    let output = generate_from_xdr(
        r"
        typedef opaque Foo[4];
        struct Bar { Foo f; };
    ",
    );
    assert_contains(&output, "pub struct Foo(pub [u8; 4]);");
    // The output includes the header, which defines the adapter itself.
    assert_not_contains(&output, r#"serde_as(as = "ArrayOrHex")"#);
}

#[test]
fn test_typedef_fixed_opaque_with_custom_str_has_no_adapter() {
    // A typedef with a custom string impl serializes through that impl.
    let output = generate_from_xdr_with_options(
        r"
        typedef opaque Foo[4];
    ",
        RustOptions {
            custom_default_impl: HashSet::new(),
            custom_str_impl: HashSet::from(["Foo".to_string()]),
            no_display_fromstr: HashSet::new(),
        },
    );
    assert_contains(&output, "pub struct Foo(pub [u8; 4]);");
    assert_not_contains(&output, r#"serde_as(as = "ArrayOrHex")"#);
}

#[test]
fn test_typedef_fixed_opaque_without_display_fromstr_serializes_as_hex() {
    // A typedef without its own Display/FromStr has nothing to serialize
    // through, so its inner array gets the adapter that writes it as hex.
    let output = generate_from_xdr_with_options(
        r"
        typedef opaque Foo[4];
    ",
        RustOptions {
            custom_default_impl: HashSet::new(),
            custom_str_impl: HashSet::new(),
            no_display_fromstr: HashSet::from(["Foo".to_string()]),
        },
    );
    assert_contains(
        &output,
        r#"pub struct Foo(
    #[cfg_attr(
        all(feature = "serde", feature = "alloc"),
        serde_as(as = "ArrayOrHex")
    )]
    pub [u8; 4],
);"#,
    );
}

#[test]
fn test_enum_member_starting_with_digit_has_json_name_and_alias() {
    let output = generate_from_xdr(
        r"
        enum Width {
            WIDTH_8_BIT = 0,
            WIDTH_16_BIT = 1
        };
    ",
    );
    assert_contains(
        &output,
        r#"pub enum Width {
    #[cfg_attr(feature = "alloc", default)]
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde(rename = "8_bit", alias = "w8_bit"))]
    W8Bit = 0,
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde(rename = "16_bit", alias = "w16_bit"))]
    W16Bit = 1,
}"#,
    );
}

#[test]
fn test_enum_member_not_starting_with_digit_has_no_rename() {
    let output = generate_from_xdr(
        r"
        enum Color {
            COLOR_RED = 0,
            COLOR_GREEN = 1
        };
    ",
    );
    assert_contains(
        &output,
        r#"pub enum Color {
    #[cfg_attr(feature = "alloc", default)]
    Red = 0,
    Green = 1,
}"#,
    );
}

#[test]
fn test_must_use_on_traits_and_inherent_methods() {
    let output = generate_from_xdr(
        r"
        enum Color {
            RED = 0,
            GREEN = 1
        };
        union Choice switch (Color c) {
            case RED:
                int x;
            case GREEN:
                void;
        };
        typedef opaque FixedBytes[4];
    ",
    );

    // Custom traits carry #[must_use] on the trait method declarations.
    assert_contains(
        &output,
        r"pub trait Name {
    #[must_use]
    fn name(&self) -> &'static str;
}",
    );
    assert_contains(
        &output,
        r"pub trait Discriminant<D> {
    #[must_use]
    fn discriminant(&self) -> D;
}",
    );
    assert_contains(
        &output,
        r"pub trait Variants<V> {
    fn variants() -> slice::Iter<'static, V>
    where
        V: Sized;
}",
    );

    // Inherent methods retain #[must_use].
    assert_contains(
        &output,
        r"impl FixedBytes {
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}",
    );
}

#[test]
fn test_no_must_use_on_trait_impls() {
    let output = generate_from_xdr(
        r"
        enum Color {
            RED = 0,
            GREEN = 1
        };
        union Choice switch (Color c) {
            case RED:
                int x;
            case GREEN:
                void;
        };
        typedef opaque FixedBytes[4];
        typedef int VarInts<4>;
    ",
    );
    assert_contains(
        &output,
        r"impl Name for Color {
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}",
    );
    assert_contains(
        &output,
        r"impl From<Color> for i32 {
    fn from(e: Color) -> Self {
        e as Self
    }
}",
    );
    assert_contains(
        &output,
        r"impl Name for Choice {
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}",
    );
    assert_contains(
        &output,
        r"impl Discriminant<Color> for Choice {
    fn discriminant(&self) -> Color {
        Self::discriminant(self)
    }
}",
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "type_enum")]
impl Name for TypeVariant {
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}"#,
    );
    assert_contains(
        &output,
        r#"#[cfg(feature = "type_enum")]
impl Name for Type {
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}"#,
    );
}

#[test]
fn test_no_must_use_on_typedef_trait_impls() {
    let output = generate_from_xdr(
        r"
        typedef opaque FixedBytes[4];
        typedef int VarInts<4>;
    ",
    );

    assert_contains(
        &output,
        r"impl From<FixedBytes> for [u8; 4] {
    fn from(x: FixedBytes) -> Self {
        x.0
    }
}",
    );
    assert_contains(
        &output,
        r"impl From<[u8; 4]> for FixedBytes {
    fn from(x: [u8; 4]) -> Self {
        FixedBytes(x)
    }
}",
    );
    assert_contains(
        &output,
        r"impl AsRef<[u8; 4]> for FixedBytes {
    fn as_ref(&self) -> &[u8; 4] {
        &self.0
    }
}",
    );
    assert_contains(
        &output,
        r"impl AsRef<[u8]> for FixedBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}",
    );
    assert_contains(
        &output,
        r"impl From<VarInts> for Vec<i32> {
    fn from(x: VarInts) -> Self {
        x.0.0
    }
}",
    );
    assert_contains(
        &output,
        r#"impl AsRef<[i32]> for VarInts {
    #[cfg(feature = "alloc")]
    fn as_ref(&self) -> &[i32] {
        &self.0.0
    }
    #[cfg(not(feature = "alloc"))]
    fn as_ref(&self) -> &[i32] {
        self.0.0
    }
}"#,
    );
}
