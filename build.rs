use std::{env, fs, path::PathBuf};

fn main() {
    for file in ["res/app.manifest", "res/app.ico", "Cargo.toml"] {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=GITHUB_REPOSITORY");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let commas = format!("{},0", version.replace('.', ","));
    let res = env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/") + "/res";
    let rc = format!(
        r#"1 ICON "{res}/app.ico"
1 24 "{res}/app.manifest"

1 VERSIONINFO
FILEVERSION {commas}
PRODUCTVERSION {commas}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "041604B0"
    BEGIN
      VALUE "CompanyName", "Ezequiel Schuster"
      VALUE "FileDescription", "VideoDesk - criado por Ezequiel Schuster"
      VALUE "FileVersion", "{version}"
      VALUE "LegalCopyright", "Ezequiel Schuster - https://informatica-ezequiel.web.app"
      VALUE "OriginalFilename", "VideoDesk.exe"
      VALUE "ProductName", "VideoDesk"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0416, 1200
  END
END
"#
    );
    let path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app.rc");
    fs::write(&path, rc).unwrap();
    embed_resource::compile(&path, embed_resource::NONE)
        .manifest_required()
        .expect("falha ao embutir icone e manifesto");
}
