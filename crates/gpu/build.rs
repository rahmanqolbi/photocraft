//! Embeds the Common-Controls v6 application manifest into this package's Windows
//! binaries (its test binaries link wgpu/winit-adjacent code that imports
//! `TaskDialog` from `comctl32.dll`, which only the v6 SxS assembly exports).
//! Without the dependency the loader binds System32's v5 comctl32 on Windows builds
//! that ship v5 there (e.g. Insider 26300) and the test binaries die at load with
//! STATUS_ENTRYPOINT_NOT_FOUND. Same manifest as `apps/photocraft/build.rs`.

#[cfg(target_os = "windows")]
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency>
<dependentAssembly>
<assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
</dependentAssembly>
</dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
<security>
<requestedPrivileges>
<requestedExecutionLevel level="asInvoker"/>
</requestedPrivileges>
</security>
</trustInfo>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
<application>
<supportedOS Id="{e2011457-1546-43c5-a5fe-008deee3d3f0}"/>
<supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
<supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>
<supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application>
</compatibility>
</assembly>
"#;

#[cfg(target_os = "windows")]
fn embed_manifest() {
    let mut res = winresource::WindowsResource::new();
    res.set_manifest(MANIFEST);
    if let Err(e) = res.compile() {
        println!("cargo:warning=embedding the Common-Controls manifest failed: {e}");
    }
}

#[cfg(not(target_os = "windows"))]
fn embed_manifest() {}

fn main() {
    embed_manifest();
}
