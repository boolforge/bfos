use std::env;
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

use bfos_bba::parse;

const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;

fn main() -> ExitCode {
    let mut args = env::args_os();
    let program = args.next().unwrap_or_default();
    let Some(path) = args.next() else {
        eprintln!("usage: {} FILE.bba", program.to_string_lossy());
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("usage: {} FILE.bba", program.to_string_lossy());
        return ExitCode::from(2);
    }

    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{}: {error}", path.to_string_lossy());
            return ExitCode::from(3);
        }
    };
    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            eprintln!("{}: {error}", path.to_string_lossy());
            return ExitCode::from(3);
        }
    };
    if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
        eprintln!(
            "{}: input must be a regular file no larger than {} bytes",
            path.to_string_lossy(),
            MAX_FILE_BYTES
        );
        return ExitCode::from(3);
    }

    let mut reader = file.take(MAX_FILE_BYTES + 1);
    let mut bytes = Vec::new();
    if let Err(error) = reader.read_to_end(&mut bytes) {
        eprintln!("{}: {error}", path.to_string_lossy());
        return ExitCode::from(3);
    }
    if !u64::try_from(bytes.len()).is_ok_and(|length| length <= MAX_FILE_BYTES) {
        eprintln!(
            "{}: input exceeded the size limit while being read",
            path.to_string_lossy()
        );
        return ExitCode::from(3);
    }

    let artifact = match parse(&bytes) {
        Ok(artifact) => artifact,
        Err(error) => {
            eprintln!("invalid BBA: {error:?}");
            return ExitCode::from(4);
        }
    };

    println!("BBA v0: valid");
    println!("file_size: {}", artifact.file_size());
    println!("chunks: {}", artifact.chunk_count());
    match artifact.manifest() {
        Some(manifest) => println!("manifest: present ({} bytes)", manifest.len()),
        None => println!("manifest: absent"),
    }

    for (index, chunk) in artifact.chunks().enumerate() {
        let kind = String::from_utf8_lossy(&chunk.kind);
        let digest = if chunk.digest_index == u32::MAX {
            "none".to_owned()
        } else {
            chunk.digest_index.to_string()
        };
        println!(
            "chunk[{index}]: type={kind} offset={} stored={} unpacked={} alignment={} codec={} critical={} digest_index={digest}",
            chunk.offset,
            chunk.stored_size,
            chunk.unpacked_size,
            chunk.alignment,
            chunk.codec,
            chunk.flags & 1 != 0
        );
    }

    ExitCode::SUCCESS
}
