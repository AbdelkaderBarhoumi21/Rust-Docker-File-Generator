use std::fs; // Importing the standard library module for file system operations
use std::io::{self, Write}; // Importing the input/output module for writing to console and handling errors
use std::path::Path; // Importing the Path module for working with file paths
                     // This function extracts the project name from Cargo.toml file
fn infer_crate_name() -> Option<String> {
    // Try to read the contents of the Cargo.toml file as a string
    let contents = fs::read_to_string("Cargo.toml").ok()?;

    // Iterate over each line in the file
    for line in contents.lines() {
        // Check if the line starts with "name" (this is the line where the project name is defined)
        //trim_start => Returns a string slice with leading whitespace removed.
        if line.trim_start().starts_with("name") {
            // Split the line by the equal sign and return the part after it, trimmed of spaces and quotes
            return line
                .split('=') // Split by the "=" symbol
                .nth(1) // Get the part after "=" Returns the nth element of the iterator.
                .map(|s| s.trim_matches(&[' ', '"'][..]).to_string());
            // Clean up and return the project name
            //This removes any spaces and quotes around the project name and returns it as a String.
            //In other words, &[' ', '"'][..] gives you a slice of the array [' ', '"'], which can be used as an argument to functions like trim_matches that expect a slice.
            //Since trim_matches works with slices, we need to provide a slice of characters (&[char]), not an array (&[char; 2]).
            //Without [..]: If you just wrote &[' ', '"'], it would be a reference to the array itself, and the type would be
            //With [..]: Adding [..] converts the array into a slice, and the type becomes &[char]
            // s.trim_matches => If s = "\"Some text\"" (with double quotes around it), the result would be "Some text".
        }
    }

    // If the "name" field is not found, return None (indicating no project name was found)
    None
}
fn main() {
    // Define the path to the Cargo.toml file (Rust project's configuration file)
    let cargo_path = Path::new("Cargo.toml");

    // Check if the Cargo.toml file exists in the current directory
    if !cargo_path.exists() {
        // If Cargo.toml does not exist, print an error message and exit
        eprintln!("❌ Not a Rust project (Cargo.toml not found).");
        return; // Return from the main function, terminating the program
    }

    // Try to get the project name from Cargo.toml, or default to "rust_app"
    let app_name = infer_crate_name().unwrap_or("rust_app".to_string());

    // Create a Dockerfile as a formatted string with multi-stage build instructions
    // Generate the content of the Dockerfile using the `format!` macro
    // This will create a multi-stage Dockerfile. In this template, `{0}` will be replaced by the project name (app_name).
    // The Dockerfile defines two stages:
    // 1. The **builder stage**:
    //    - Uses the Rust official image (`rust:1.74`) to build the application.
    //    - The `WORKDIR` is set to `/usr/src/{0}` (where `{0}` will be replaced by the app_name).
    //    - The project files are copied into the container and then compiled using `cargo build --release`.
    //
    // 2. The **runtime stage**:
    //    - Uses a smaller, lighter Debian image (`debian:bookworm-slim`), which doesn't contain all the build tools.
    //    - The `WORKDIR` is set to `/app`.
    //    - The compiled binary is copied from the builder stage to the runtime stage.
    //    - The `CMD` instruction specifies the command to run when the container starts, which is the compiled executable.
    let dockerfile = format!(
        r#"FROM rust:1.74 AS builder
WORKDIR /usr/src/{0}
COPY . .
RUN cargo build --release
        
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /usr/src/{0}/target/release/{0} /app/{0}
CMD ["./{0}"]
"#,
        app_name // Insert the project name (app_name) into the Dockerfile template
    );

    // Write the generated Dockerfile content to a file named "Dockerfile"
    fs::write("Dockerfile", dockerfile).expect("❌ Failed to write Dockerfile");

    // Print a success message to the console with the generated project name
    println!("✅ Dockerfile generated for `{}`!", app_name);
}
