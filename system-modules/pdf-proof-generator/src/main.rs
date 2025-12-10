use printpdf::*;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::fs::File;
use std::io::BufWriter;
use qrcode::QrCode;
use image::ImageFormat;

#[derive(Debug, Serialize, Deserialize)]
struct ProofOfFundsData {
    certificate_id: String,
    issue_date: DateTime<Utc>,
    beneficiary_name: String,
    beneficiary_address: String,
    proven_amount_usd: f64,
    collateral_description: String,
    collateral_value_usd: f64,
    reserve_ratio_percent: f64,
    merkle_root: String,
    bls_signature: String,
    ipfs_cid: String,
    validator_count: u32,
}

fn generate_pdf_proof_of_funds(data: ProofOfFundsData, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Create PDF document (A4 size: 210mm x 297mm)
    let (doc, page1, layer1) = PdfDocument::new(
        "Optima Global Proof of Funds",
        Mm(210.0),
        Mm(297.0),
        "Layer 1"
    );
    
    let current_layer = doc.get_page(page1).get_layer(layer1);
    
    // Load fonts
    let font_data = include_bytes!("../fonts/Roboto-Regular.ttf");
    let font = doc.add_external_font(font_data.as_ref())?;
    let font_bold_data = include_bytes!("../fonts/Roboto-Bold.ttf");
    let font_bold = doc.add_external_font(font_bold_data.as_ref())?;
    
    // ===============================
    // HEADER SECTION
    // ===============================
    current_layer.use_text("OPTIMA GLOBAL", 48.0, Mm(105.0), Mm(270.0), &font_bold);
    current_layer.use_text("PROOF OF FUNDS CERTIFICATE", 24.0, Mm(60.0), Mm(260.0), &font_bold);
    
    // Horizontal line
    let line = Line {
        points: vec![
            (Point::new(Mm(20.0), Mm(255.0)), false),
            (Point::new(Mm(190.0), Mm(255.0)), false),
        ],
        is_closed: false,
    };
    current_layer.add_shape(line);
    
    // ===============================
    // CERTIFICATE INFO
    // ===============================
    let mut y_position = 245.0;
    
    current_layer.use_text("Certificate ID:", 12.0, Mm(20.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.certificate_id, 12.0, Mm(70.0), Mm(y_position), &font);
    
    y_position -= 8.0;
    current_layer.use_text("Issue Date:", 12.0, Mm(20.0), Mm(y_position), &font_bold);
    current_layer.use_text(
        &data.issue_date.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        12.0,
        Mm(70.0),
        Mm(y_position),
        &font
    );
    
    y_position -= 15.0;
    
    // ===============================
    // BENEFICIARY SECTION
    // ===============================
    current_layer.use_text("BENEFICIARY INFORMATION", 14.0, Mm(20.0), Mm(y_position), &font_bold);
    y_position -= 8.0;
    
    current_layer.use_text("Name:", 11.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.beneficiary_name, 11.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 7.0;
    current_layer.use_text("Address:", 11.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.beneficiary_address, 10.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 15.0;
    
    // ===============================
    // PROVEN FUNDS SECTION
    // ===============================
    current_layer.use_text("PROVEN FUNDS", 14.0, Mm(20.0), Mm(y_position), &font_bold);
    y_position -= 10.0;
    
    let proven_amount_str = format!("${:,.2}", data.proven_amount_usd);
    current_layer.use_text(&proven_amount_str, 28.0, Mm(60.0), Mm(y_position), &font_bold);
    current_layer.use_text("USD", 20.0, Mm(140.0), Mm(y_position), &font);
    
    y_position -= 15.0;
    
    // ===============================
    // COLLATERAL SECTION
    // ===============================
    current_layer.use_text("COLLATERAL BACKING", 14.0, Mm(20.0), Mm(y_position), &font_bold);
    y_position -= 8.0;
    
    current_layer.use_text("Type:", 11.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.collateral_description, 10.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 7.0;
    current_layer.use_text("Value:", 11.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(
        &format!("${:,.2} USD", data.collateral_value_usd),
        11.0,
        Mm(60.0),
        Mm(y_position),
        &font
    );
    
    y_position -= 7.0;
    current_layer.use_text("Reserve Ratio:", 11.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(
        &format!("{:.2}%", data.reserve_ratio_percent),
        11.0,
        Mm(60.0),
        Mm(y_position),
        &font
    );
    
    y_position -= 15.0;
    
    // ===============================
    // CRYPTOGRAPHIC VERIFICATION
    // ===============================
    current_layer.use_text("CRYPTOGRAPHIC VERIFICATION", 14.0, Mm(20.0), Mm(y_position), &font_bold);
    y_position -= 8.0;
    
    current_layer.use_text("Merkle Root:", 9.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.merkle_root[..16], 8.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 6.0;
    current_layer.use_text("BLS Signature:", 9.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.bls_signature[..16], 8.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 6.0;
    current_layer.use_text("IPFS Anchor:", 9.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(&data.ipfs_cid, 8.0, Mm(60.0), Mm(y_position), &font);
    
    y_position -= 6.0;
    current_layer.use_text("Validators:", 9.0, Mm(25.0), Mm(y_position), &font_bold);
    current_layer.use_text(
        &format!("{} / 5 (2/3 threshold)", data.validator_count),
        9.0,
        Mm(60.0),
        Mm(y_position),
        &font
    );
    
    // ===============================
    // QR CODE (Verification URL)
    // ===============================
    let verification_url = format!("https://optimaglobal.ai/verify/pof/{}", data.certificate_id);
    let qr_code = QrCode::new(verification_url.as_bytes())?;
    let qr_image = qr_code.render::<image::Luma<u8>>().build();
    
    // Save QR code temporarily
    let qr_path = "/tmp/qr_temp.png";
    qr_image.save(qr_path)?;
    
    // Add QR code to PDF (bottom right corner)
    let qr_image_file = std::fs::read(qr_path)?;
    let qr_image_obj = Image::try_from(image::load_from_memory(&qr_image_file)?)?;
    qr_image_obj.add_to_layer(
        current_layer.clone(),
        ImageTransform {
            translate_x: Some(Mm(150.0)),
            translate_y: Some(Mm(30.0)),
            scale_x: Some(0.3),
            scale_y: Some(0.3),
            ..Default::default()
        }
    );
    
    // ===============================
    // FOOTER
    // ===============================
    current_layer.use_text(
        "Verify online: https://optimaglobal.ai/verify",
        8.0,
        Mm(20.0),
        Mm(20.0),
        &font
    );
    current_layer.use_text(
        "Optima Global Settlement Infrastructure | institutional@optimaglobal.ai",
        8.0,
        Mm(20.0),
        Mm(15.0),
        &font
    );
    current_layer.use_text(
        "This certificate is cryptographically signed and anchored on IPFS.",
        7.0,
        Mm(20.0),
        Mm(10.0),
        &font
    );
    
    // Save PDF
    doc.save(&mut BufWriter::new(File::create(output_path)?))?;
    
    println!("✅ PDF Proof of Funds generated: {}", output_path);
    println!("   Certificate ID: {}", data.certificate_id);
    println!("   Proven Amount: ${:,.2}", data.proven_amount_usd);
    println!("   IPFS: {}", data.ipfs_cid);
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Example usage
    let sample_data = ProofOfFundsData {
        certificate_id: "POF-2024-12-09-001".to_string(),
        issue_date: Utc::now(),
        beneficiary_name: "Ahmad Kevan (Optima Global)".to_string(),
        beneficiary_address: "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb".to_string(),
        proven_amount_usd: 91_698_750.00,
        collateral_description: "€200M Santander Promissory Notes (10 instruments)".to_string(),
        collateral_value_usd: 220_000_000.00,
        reserve_ratio_percent: 150.0,
        merkle_root: "0xf4a3b27e8d9c1a5f6e2d3b4c7a8e9f1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f".to_string(),
        bls_signature: "0xa1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2".to_string(),
        ipfs_cid: "QmcvfkDSb1NwY4RWUtTAUX6zg2f479A48n2LRuGDb4kx5D".to_string(),
        validator_count: 5,
    };
    
    generate_pdf_proof_of_funds(sample_data, "OPTIMA-PROOF-OF-FUNDS.pdf")?;
    
    Ok(())
}
