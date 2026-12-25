//! # pretty-simple-display
//!
//! Custom derive macros for JSON serialization with pretty and simple formatting options.
//!
//! This crate provides four derive macros that implement `Debug` and `Display` traits using JSON serialization:
//!
//! - **`DebugPretty`**: Implements `Debug` with pretty-printed JSON output
//! - **`DisplayPretty`**: Implements `Display` with pretty-printed JSON output  
//! - **`DebugSimple`**: Implements `Debug` with compact JSON output
//! - **`DisplaySimple`**: Implements `Display` with compact JSON output
//!
//! ## Quick Start
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! pretty-simple-display = "0.1.1"
//! serde = { version = "1.0", features = ["derive"] }
//! serde_json = "1.0"
//! ```
//!
//! ## Basic Usage
//!
//! ```rust
//! use pretty_simple_display::{DebugPretty, DisplaySimple};
//! use serde::Serialize;
//!
//! #[derive(Serialize, DebugPretty, DisplaySimple)]
//! struct User {
//!     id: u64,
//!     name: String,
//!     email: String,
//! }
//!
//! let user = User {
//!     id: 1,
//!     name: "Alice".to_string(),
//!     email: "alice@example.com".to_string(),
//! };
//!
//! // Pretty-printed JSON via Debug
//! format!("{:?}", user);
//! // Compact JSON via Display  
//! format!("{}", user);
//! ```
//!
//! ## Output Comparison
//!
//! ### Pretty vs Simple Formatting
//!
//! **Pretty formatting** (using `DebugPretty` or `DisplayPretty`):
//! ```json
//! {
//!   "id": 1,
//!   "name": "Alice",
//!   "email": "alice@example.com"
//! }
//! ```
//!
//! **Simple formatting** (using `DebugSimple` or `DisplaySimple`):
//! ```json
//! {"id":1,"name":"Alice","email":"alice@example.com"}
//! ```
//!
//! ## Advanced Usage
//!
//! ### Multiple Derives on Same Struct
//!
//! ```rust
//! use pretty_simple_display::{DebugPretty, DisplaySimple};
//! use serde::Serialize;
//!
//! #[derive(Serialize, DebugPretty, DisplaySimple)]
//! struct Product {
//!     id: u32,
//!     name: String,
//!     price: f64,
//! }
//!
//! let product = Product {
//!     id: 123,
//!     name: "Widget".to_string(),
//!     price: 29.99,
//! };
//!
//! // Debug uses pretty formatting
//! println!("{:?}", product);
//! // Output:
//! // {
//! //   "id": 123,
//! //   "name": "Widget",
//! //   "price": 29.99
//! // }
//!
//! // Display uses simple formatting  
//! println!("{}", product);
//! // Output: {"id":123,"name":"Widget","price":29.99}
//! ```
//!
//! ### Working with Enums
//!
//! ```rust
//! use pretty_simple_display::DebugPretty;
//! use serde::Serialize;
//!
//! #[derive(Serialize, DebugPretty)]
//! enum Status {
//!     Active,
//!     Inactive,
//!     Pending { reason: String },
//! }
//!
//! let status1 = Status::Active;
//! let status2 = Status::Pending { reason: "Verification".to_string() };
//!
//! println!("{:?}", status1); // "Active"
//! println!("{:?}", status2);
//! // {
//! //   "Pending": {
//! //     "reason": "Verification"
//! //   }
//! // }
//! ```
//!
//! ### Nested Structures
//!
//! ```rust
//! use pretty_simple_display::DisplaySimple;
//! use serde::Serialize;
//!
//! #[derive(Serialize)]
//! struct Address {
//!     street: String,
//!     city: String,
//! }
//!
//! #[derive(Serialize, DisplaySimple)]
//! struct Person {
//!     name: String,
//!     address: Address,
//!     tags: Vec<String>,
//! }
//!
//! let person = Person {
//!     name: "John".to_string(),
//!     address: Address {
//!         street: "123 Main St".to_string(),
//!         city: "Anytown".to_string(),
//!     },
//!     tags: vec!["developer".to_string(), "rust".to_string()],
//! };
//!
//! println!("{}", person);
//! // {"name":"John","address":{"street":"123 Main St","city":"Anytown"},"tags":["developer","rust"]}
//! ```
//!
//! ## Error Handling
//!
//! All macros handle serialization errors gracefully by displaying an error message instead of panicking:
//!
//! ```text
//! Error serializing to JSON: <error_details>
//! ```
//!
//! ## Requirements
//!
//! - Your struct must implement `serde::Serialize`
//! - The `serde` crate must be available in your dependencies
//! - Compatible with all types that serde can serialize (structs, enums, primitives, collections, etc.)
//!
//! ## Feature Comparison
//!
//! | Derive Macro | Trait | Format | Use Case |
//! |--------------|-------|---------|----------|
//! | `DebugPretty` | `Debug` | Pretty JSON | Development, debugging, logs |
//! | `DisplayPretty` | `Display` | Pretty JSON | User-facing output, formatted display |
//! | `DebugSimple` | `Debug` | Compact JSON | Performance-critical debugging |
//! | `DisplaySimple` | `Display` | Compact JSON | APIs, compact serialization |

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{DeriveInput, GenericParam, Generics, parse_macro_input, parse_quote};

/// Adds `::serde::Serialize` bounds to every type parameter so generic types
/// can derive JSON formatting without requiring manual bounds on the struct.
fn add_serialize_bounds(mut generics: Generics) -> Generics {
    for param in &mut generics.params {
        if let GenericParam::Type(type_param) = param {
            type_param.bounds.push(parse_quote!(::serde::Serialize));
        }
    }
    generics
}

/// Shared implementation for all four JSON `Debug`/`Display` derive macros.
fn derive_json_fmt(
    input: TokenStream,
    trait_path: TokenStream2,
    serializer: TokenStream2,
) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let generics = add_serialize_bounds(input.generics);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let expanded = quote! {
        impl #impl_generics #trait_path for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                match #serializer(self) {
                    ::core::result::Result::Ok(json) => ::core::write!(f, "{json}"),
                    ::core::result::Result::Err(e) => {
                        ::core::write!(f, "Error serializing to JSON: {e}")
                    }
                }
            }
        }
    };

    TokenStream::from(expanded)
}

/// Derive macro that implements `Debug` using pretty-printed JSON serialization.
///
/// Generates a `core::fmt::Debug` implementation backed by
/// `serde_json::to_string_pretty`. Supports structs, enums, lifetimes, generics,
/// const generics, and `where` clauses.
///
/// # Example
/// ```rust
/// use pretty_simple_display::DebugPretty;
/// use serde::Serialize;
///
/// #[derive(Serialize, DebugPretty)]
/// struct User<T> {
///     id: u64,
///     payload: T,
/// }
///
/// let user = User { id: 1, payload: "Alice" };
/// let formatted = format!("{user:?}");
/// assert!(formatted.contains("\"id\": 1"));
/// ```
#[proc_macro_derive(DebugPretty)]
pub fn derive_debug_pretty(input: TokenStream) -> TokenStream {
    derive_json_fmt(
        input,
        quote!(::core::fmt::Debug),
        quote!(::serde_json::to_string_pretty),
    )
}

/// Derive macro that implements `Display` using pretty-printed JSON serialization.
///
/// Generates a `core::fmt::Display` implementation backed by
/// `serde_json::to_string_pretty`. Supports structs, enums, lifetimes, generics,
/// const generics, and `where` clauses.
///
/// # Example
/// ```rust
/// use pretty_simple_display::DisplayPretty;
/// use serde::Serialize;
///
/// #[derive(Serialize, DisplayPretty)]
/// struct User {
///     id: u64,
///     name: String,
/// }
///
/// let user = User { id: 1, name: "Alice".to_string() };
/// let formatted = format!("{user}");
/// assert!(formatted.contains("\"name\": \"Alice\""));
/// ```
#[proc_macro_derive(DisplayPretty)]
pub fn derive_display_pretty(input: TokenStream) -> TokenStream {
    derive_json_fmt(
        input,
        quote!(::core::fmt::Display),
        quote!(::serde_json::to_string_pretty),
    )
}

/// Derive macro that implements `Display` using compact JSON serialization.
///
/// Generates a `core::fmt::Display` implementation backed by
/// `serde_json::to_string`. Supports structs, enums, lifetimes, generics,
/// const generics, and `where` clauses.
///
/// # Example
/// ```rust
/// use pretty_simple_display::DisplaySimple;
/// use serde::Serialize;
///
/// #[derive(Serialize, DisplaySimple)]
/// struct User {
///     id: u64,
///     name: String,
/// }
///
/// let user = User { id: 1, name: "Alice".to_string() };
/// assert_eq!(format!("{user}"), r#"{"id":1,"name":"Alice"}"#);
/// ```
#[proc_macro_derive(DisplaySimple)]
pub fn derive_display_simple(input: TokenStream) -> TokenStream {
    derive_json_fmt(
        input,
        quote!(::core::fmt::Display),
        quote!(::serde_json::to_string),
    )
}

/// Derive macro that implements `Debug` using compact JSON serialization.
///
/// Generates a `core::fmt::Debug` implementation backed by
/// `serde_json::to_string`. Supports structs, enums, lifetimes, generics,
/// const generics, and `where` clauses.
///
/// # Example
/// ```rust
/// use pretty_simple_display::DebugSimple;
/// use serde::Serialize;
///
/// #[derive(Serialize, DebugSimple)]
/// struct User {
///     id: u64,
///     name: String,
/// }
///
/// let user = User { id: 1, name: "Alice".to_string() };
/// assert_eq!(format!("{user:?}"), r#"{"id":1,"name":"Alice"}"#);
/// ```
#[proc_macro_derive(DebugSimple)]
pub fn derive_debug_simple(input: TokenStream) -> TokenStream {
    derive_json_fmt(
        input,
        quote!(::core::fmt::Debug),
        quote!(::serde_json::to_string),
    )
}
