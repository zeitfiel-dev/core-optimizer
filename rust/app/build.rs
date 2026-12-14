fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../../CoreOptimizer.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../CoreOptimizer.ico");
        res.set("ProductName", "Core Optimizer");
        res.set(
            "FileDescription",
            "Core Optimizer — Windows Performance & Diagnostics Utility",
        );
        res.set("CompanyName", "Core Optimizer Project");
        res.set("OriginalFilename", "CoreOptimizer.exe");
        res.set("InternalName", "CoreOptimizer");
        res.set("FileVersion", "0.1.0.0");
        res.set("ProductVersion", "0.1.0.0");
        res.set("Comments", "Standalone Windows system diagnostics and performance utility");
        res.set("LegalCopyright", "Copyright (c) 2026 Core Optimizer Project");
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity version="0.1.0.0" processorArchitecture="*" name="CoreOptimizer.Desktop" type="win32"/>
  <description>Core Optimizer — Windows Performance &amp; Diagnostics Utility</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>"#,
        );
        res.compile()
            .expect("embedding Windows icon, version info, and manifest");
    }
}
