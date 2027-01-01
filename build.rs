// DeltaUI icon: generated from geometric primitives; no external artwork.
fn make_icon(path: &std::path::Path) -> std::io::Result<()> {
    let sizes = [16u32, 32, 48, 64, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    let mut offset = 6 + 16 * sizes.len() as u32;
    for n in sizes {
        let stride = ((n + 31) / 32) * 4;
        let mut dib = Vec::new();
        for v in [40u32, n, n * 2] { dib.extend(v.to_le_bytes()); }
        dib.extend(1u16.to_le_bytes());
        dib.extend(32u16.to_le_bytes());
        for v in [0u32, n*n*4, 0, 0, 0, 0] { dib.extend(v.to_le_bytes()); }
        let mut mask = vec![0u8; (stride*n) as usize];
        for row in 0..n {
            for x in 0..n {
                let px = (x as f32 + 0.5) / n as f32;
                let py = 1.0 - (row as f32 + 0.5) / n as f32;
                let dx = (px-0.5).abs();
                let dy = (py-0.5).abs();
                let inside = (dx-0.33).max(0.0).powi(2) + (dy-0.33).max(0.0).powi(2) <= 0.14f32.powi(2);
                // Beveled keycaps, soft cast shadows and a subtly lit tile.
                let rounded = |a:f32,b:f32,w:f32,h:f32,r:f32| {
                    let u = ((px-a-w/2.0).abs()-(w/2.0-r)).max(0.0);
                    let v = ((py-b-h/2.0).abs()-(h/2.0-r)).max(0.0);
                    u*u+v*v <= r*r
                };
                let shade = |c:[u8;3], k:f32| -> [u8;4] {
                    [(c[0] as f32*k).clamp(0.0,255.0) as u8,
                     (c[1] as f32*k).clamp(0.0,255.0) as u8,
                     (c[2] as f32*k).clamp(0.0,255.0) as u8,255]
                };
                let mut rgba = if inside { shade([31,39,53],1.18-0.23*px-0.23*py) } else { [0,0,0,0] };
                if inside {
                    for (a,b,w,c) in [(0.20f32,0.19f32,0.26f32,[245,150,55]),
                                      (0.54,0.19,0.26,[242,244,248]),
                                      (0.20,0.53,0.60,[128,135,146])] {
                        if rounded(a+0.035,b+0.045,w,0.26,0.045) { rgba=shade([12,16,24],1.0); }
                        if rounded(a+0.018,b+0.022,w,0.26,0.042) { rgba=shade(c,0.57); }
                        if rounded(a,b,w,0.24,0.042) { rgba=shade(c,1.08-0.12*((px-a)/w)-0.10*((py-b)/0.24)); }
                        if rounded(a+0.018,b+0.014,w-0.036,0.19,0.032) {
                            rgba=shade(c,1.18-0.15*((px-a)/w)-0.15*((py-b)/0.24));
                        }
                    }
                }
                dib.extend([rgba[2],rgba[1],rgba[0],rgba[3]]);
                if !inside { mask[(row*stride+x/8) as usize] |= 0x80 >> (x%8); }
            }
        }
        dib.extend(mask);
        ico.extend([n as u8,n as u8,0,0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((dib.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += dib.len() as u32;
        images.push(dib);
    }
    for image in images { ico.extend(image); }
    std::fs::write(path, ico)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=DELTA_INSTALLER_ICON");
    if cfg!(target_os = "windows") {
        let icon = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("DeltaUI.ico");
        make_icon(&icon).expect("Cannot generate DeltaUI icon");
        if let Some(destination) = std::env::var_os("DELTA_INSTALLER_ICON") {
            let destination = std::path::PathBuf::from(destination);
            println!("cargo:rerun-if-changed={}", destination.display());
            std::fs::copy(&icon, destination).expect("Cannot export DeltaUI installer icon");
        }
        winres::WindowsResource::new()
            .set("LegalCopyright", "Copyright (c) 2026 Gniewomir Makowski")
            .set("ProductName", "DeltaUI")
            .set("FileDescription", "DeltaUI keyboard configurator")
            .set("OriginalFilename", "DeltaUI_Redesign.exe")
            .set_icon(icon.to_str().expect("Icon path"))
            .compile()
            .expect("Cannot compile DeltaUI resources");
    }
}
