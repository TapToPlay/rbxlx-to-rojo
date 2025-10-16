// Simple converter: RBXL (binary) → RBXLX (XML)
// This tool converts Roblox binary files to XML format

use std::{
    env,
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
    process,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input.rbxl> <output.rbxlx>", args[0]);
        eprintln!("\nConverts Roblox binary (.rbxl) files to XML (.rbxlx) format.");
        process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    // Check input file exists
    if !Path::new(input_path).exists() {
        eprintln!("Error: Input file '{}' not found", input_path);
        process::exit(1);
    }

    eprintln!("Converting {} to {}...", input_path, output_path);

    // Read binary file
    let input_file = match File::open(input_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error opening input file: {}", e);
            process::exit(1);
        }
    };
    let reader = BufReader::new(input_file);

    // Parse binary format
    eprintln!("Parsing binary format...");
    let tree = match rbx_binary::from_reader(reader) {
        Ok(tree) => tree,
        Err(e) => {
            eprintln!("Error parsing binary file: {}", e);
            process::exit(1);
        }
    };

    // Write XML format
    eprintln!("Writing XML format...");
    let output_file = match File::create(output_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error creating output file: {}", e);
            process::exit(1);
        }
    };
    let writer = BufWriter::new(output_file);

    let root_refs: Vec<_> = tree.root().children().to_vec();
    let encode_options = rbx_xml::EncodeOptions::default();
    if let Err(e) = rbx_xml::to_writer(writer, &tree, &root_refs, encode_options) {
        eprintln!("Error writing XML file: {}", e);
        process::exit(1);
    }

    eprintln!("Conversion complete!");
}

