use structopt::StructOpt;
use toml::Value;

use std::collections::hash_map::DefaultHasher;
use std::fs::{copy, create_dir, read_to_string};
use std::path::PathBuf;

#[derive(StructOpt, Debug)]
/// structure representing command line arguments
struct Opt {
	#[structopt(name = "FILE")]
	/// The input file.
	/// It contains all the settings related to substitution
	toml: PathBuf,

	#[structopt(short, long, default_value = "output")]
	/// Output directory.
	output: PathBuf,

	#[structopt(short, long)]
	/// Template to be processed.
	/// if a directory, then all the unspecified
	/// files will be copied to the output as well.
	template: PathBuf,
}

fn replace(input: String, rules: &[(&str, &str)]) -> String {
	unimplemented!();
}

fn main() {
	// parse command line arguments
	let opt = Opt::from_args();
	//println!("{:?}", opt);

	// parse toml
	let value = read_to_string(&opt.toml).unwrap().parse::<Value>().unwrap();
	println!("{:#?}", value);

	// create output directory
	// if it doesn't exist
	if (!opt.output.exists()) {
		create_dir(&opt.output).unwrap();
	}

	// read template
	let input = read_to_string(
		&[opt.output, PathBuf::from("front.html")]
			.iter()
			.collect::<PathBuf>(),
	);

	// create rules
	let page = value.get("page").unwrap().as_array().unwrap();

	println!("{:#?}", page);
}
