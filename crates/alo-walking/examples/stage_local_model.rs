//! Prepare only the measured Ollama profile for an offline, disposable Walk.
//! No network, runtime, settings changes or model grants. See docs/walks/walks-on-github.md.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;

/// Exact bytes from the successful 7B evaluation on Ollama 0.34.0.
const MANIFEST: &[u8] = include_bytes!("grade-qwen7.json");
/// Ollama resolves this name to the latest manifest inside the directory.
const PROFILE: &str = "manifests/registry.ollama.ai/library/grade-qwen7";
/// The measured Linux CPU model metadata, including its final newline.
const CONFIG: &[u8] = concat!(r#"{"model_format":"gguf","model_family":"qwen2","model_families":["qwen2"],"model_type":"7.6B","file_type":"Q4_K_M","architecture":"amd64","os":"linux"}"#, "\n").as_bytes();
/// Generation parameters for this profile only.
const PARAMS: &[u8] = concat!(
    r#"{"num_ctx":8192,"num_predict":256,"seed":42,"temperature":0,"use_mmap":true}"#,
    "\n"
)
.as_bytes();

/// Report an input that cannot produce the measured profile.
fn invalid(detail: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, detail)
}

/// Stream the declared length with bounded memory and reject extra bytes.
fn copy_blob(input: impl Read, output: &mut impl Write, size: u64, digest: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(128 * 1024, input.take(size));
    let mut hash = Sha256::new();
    let mut remaining = size;
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            break;
        }
        let count = bytes.len();
        hash.update(bytes);
        output.write_all(bytes)?;
        remaining -= count as u64;
        reader.consume(count);
    }
    let mut extra = [0];
    if remaining != 0 || reader.into_inner().into_inner().read(&mut extra)? != 0 {
        return Err(invalid("unexpected model blob length"));
    }
    if format!("{:x}", hash.finalize()) != digest {
        return Err(invalid("model blob SHA-256 mismatch"));
    }
    Ok(())
}

/// Build a fresh store using only the files named by the embedded manifest.
fn stage(source: &Path, destination: &Path, manifest: &[u8]) -> io::Result<()> {
    let metadata: Value = serde_json::from_slice(manifest)?;
    let layers = metadata
        .get("layers")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("missing layers"))?;
    // Never merge into an existing store. The private staging directory is
    // discarded on failure, and the manifest becomes visible last.
    fs::create_dir(destination)?;
    let staging = tempfile::tempdir_in(destination)?;
    let config = metadata
        .get("config")
        .ok_or_else(|| invalid("missing config"))?;
    for item in layers.iter().chain([config]) {
        let digest = item
            .get("digest")
            .and_then(Value::as_str)
            .and_then(|s| s.strip_prefix("sha256:"))
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| invalid("invalid blob digest"))?;
        let size = item
            .get("size")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("missing blob size"))?;
        let name = format!("sha256-{digest}");
        let mut output = File::create_new(staging.path().join(&name))?;
        match item.get("mediaType").and_then(Value::as_str) {
            Some("application/vnd.ollama.image.params") => {
                copy_blob(PARAMS, &mut output, size, digest)?
            }
            Some("application/vnd.docker.container.image.v1+json") => {
                copy_blob(CONFIG, &mut output, size, digest)?
            }
            _ => copy_blob(
                File::open(source.join("blobs").join(&name))?,
                &mut output,
                size,
                digest,
            )?,
        }
    }
    let profile = destination.join(PROFILE);
    fs::create_dir_all(&profile)?;
    let mut ready = tempfile::NamedTempFile::new_in(&profile)?;
    ready.write_all(manifest)?;
    fs::rename(staging.path(), destination.join("blobs"))?;
    ready.persist_noclobber(profile.join("latest"))?;
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [source, destination] = args.as_slice() else {
        return Err(invalid(
            "usage: stage_local_model OLLAMA_MODELS NEW_DIRECTORY",
        ));
    };
    stage(Path::new(source), Path::new(destination), MANIFEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_matches_the_measured_manifest() -> io::Result<()> {
        assert_eq!(
            format!("{:x}", Sha256::digest(MANIFEST)),
            "bd75424089debbbafb2ef0582587f6f33cddf6e3ef7d1f3a2ca806cf74c05a16"
        );
        copy_blob(
            PARAMS,
            &mut io::sink(),
            77,
            "dad232bd966588395fd2175daaf2ce1e029300df9cccab54904b476655a46692",
        )?;
        copy_blob(
            CONFIG,
            &mut io::sink(),
            151,
            "6002f96d74c53194021ca7213d88226dee6f5c861261f94d41543c3d66e699b3",
        )
    }

    #[test]
    fn only_complete_verified_content_gets_a_manifest() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let source = root.path().join("blobs");
        fs::create_dir(&source)?;
        let mut manifest: Value = serde_json::from_slice(MANIFEST)?;
        let data = vec![42_u8; 150_000];
        let digest = format!("{:x}", Sha256::digest(&data));
        let name = format!("sha256-{digest}");
        let layers = manifest
            .get_mut("layers")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| invalid("missing layers"))?;
        layers.retain(|v| {
            v.get("mediaType").and_then(Value::as_str)
                == Some("application/vnd.ollama.image.params")
        });
        layers.push(serde_json::json!({"digest":format!("sha256:{digest}"),"size":data.len(),"mediaType":"application/vnd.ollama.image.model"}));
        let bytes = serde_json::to_vec(&manifest)?;
        for (case, contents) in [
            ("short", vec![42; 149_999]),
            ("long", vec![42; 150_001]),
            ("different", vec![41; 150_000]),
        ] {
            let dest = root.path().join(case);
            fs::write(source.join(&name), contents)?;
            let err = stage(root.path(), &dest, &bytes)
                .err()
                .ok_or_else(|| invalid("accepted corrupt model"))?;
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read_dir(dest)?.count(), 0);
        }
        let dest = root.path().join("ready");
        fs::write(source.join(&name), &data)?;
        fs::write(source.join("unrelated"), "private")?;
        stage(root.path(), &dest, &bytes)?;
        assert_eq!(fs::read(dest.join(PROFILE).join("latest"))?, bytes);
        assert_eq!(fs::read(dest.join("blobs").join(&name))?, data);
        assert_eq!(fs::read_dir(dest.join("blobs"))?.count(), 3);
        assert!(stage(root.path(), &dest, &bytes).is_err());
        assert_eq!(fs::read(dest.join(PROFILE).join("latest"))?, bytes);
        Ok(())
    }
}
