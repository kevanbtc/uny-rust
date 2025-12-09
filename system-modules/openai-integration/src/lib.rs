/// OpenAI Integration Module for Unykorn L1
/// 
/// Provides AI capabilities for:
/// - Voice transcription (Whisper API)
/// - TLD name suggestions
/// - Certificate text generation
/// - Affiliate pitch generation
/// - RWA asset verification
/// - PoF certificate descriptions

use anyhow::{Result, Context};
use async_openai::{
    Client,
    types::{
        ChatCompletionRequestMessage, CreateChatCompletionRequestArgs,
        CreateTranscriptionRequestArgs, AudioInput, AudioResponseFormat,
        CreateImageRequestArgs, ImageSize, ImageQuality,
    },
};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub struct OpenAIService {
    client: Client<async_openai::config::OpenAIConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TLDSuggestion {
    pub tld: String,
    pub tagline: String,
    pub use_cases: Vec<String>,
    pub target_audience: String,
    pub estimated_value: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CertificateText {
    pub title: String,
    pub description: String,
    pub legal_notice: String,
    pub validator_summary: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AffiliatePitch {
    pub headline: String,
    pub benefits: Vec<String>,
    pub call_to_action: String,
    pub social_proof: String,
}

impl OpenAIService {
    /// Create new OpenAI service with API key from environment
    pub fn new() -> Result<Self> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .context("OPENAI_API_KEY environment variable not set")?;
        
        let config = async_openai::config::OpenAIConfig::new()
            .with_api_key(api_key);
        
        let client = Client::with_config(config);
        
        Ok(Self { client })
    }
    
    /// Transcribe audio file to text using Whisper
    pub async fn transcribe_audio(&self, audio_path: &Path) -> Result<String> {
        let audio_bytes = tokio::fs::read(audio_path).await?;
        
        let request = CreateTranscriptionRequestArgs::default()
            .file(audio_path)
            .model("whisper-1")
            .response_format(AudioResponseFormat::Text)
            .build()?;
        
        let response = self.client
            .audio()
            .transcribe(request)
            .await?;
        
        Ok(response.text)
    }
    
    /// Generate TLD name suggestions based on user input
    pub async fn suggest_tlds(&self, industry: &str, keywords: &str, count: usize) -> Result<Vec<TLDSuggestion>> {
        let prompt = format!(
            "Generate {} unique, creative TLD (top-level domain) suggestions for the {} industry using these keywords: {}.\n\n\
            For each TLD, provide:\n\
            1. The TLD name (without dot, 2-10 characters)\n\
            2. A catchy tagline\n\
            3. 3-5 use cases\n\
            4. Target audience\n\
            5. Estimated market value tier (Startup, Growth, Enterprise)\n\n\
            Return as JSON array of objects with keys: tld, tagline, use_cases (array), target_audience, estimated_value",
            count, industry, keywords
        );
        
        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-4o")
            .messages(vec![
                ChatCompletionRequestMessage::System(async_openai::types::ChatCompletionRequestSystemMessage {
                    content: async_openai::types::ChatCompletionRequestSystemMessageContent::Text(
                        "You are a creative branding expert specializing in domain names and Web3 identity.".to_string()
                    ),
                    name: None,
                }),
                ChatCompletionRequestMessage::User(async_openai::types::ChatCompletionRequestUserMessage {
                    content: async_openai::types::ChatCompletionRequestUserMessageContent::Text(prompt),
                    name: None,
                }),
            ])
            .temperature(0.9)
            .max_tokens(2000u32)
            .build()?;
        
        let response = self.client.chat().create(request).await?;
        
        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.as_ref())
            .context("No response from OpenAI")?;
        
        // Parse JSON response
        let suggestions: Vec<TLDSuggestion> = serde_json::from_str(content)?;
        
        Ok(suggestions)
    }
    
    /// Generate certificate text for TLD NFT
    pub async fn generate_certificate_text(&self, tld: &str, owner: &str, tier: u8) -> Result<CertificateText> {
        let tier_name = match tier {
            0 => "Standard",
            1 => "Professional",
            2 => "Premium",
            _ => "Unknown",
        };
        
        let prompt = format!(
            "Generate professional certificate text for a soulbound TLD NFT with these details:\n\
            - TLD: .{}\n\
            - Owner: {}\n\
            - Tier: {}\n\n\
            The certificate should include:\n\
            1. A formal title\n\
            2. A description explaining ownership and rights\n\
            3. A legal notice about soulbound nature\n\
            4. A validator summary mentioning the 6-class Unykorn L1 network\n\n\
            Return as JSON with keys: title, description, legal_notice, validator_summary",
            tld, owner, tier_name
        );
        
        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-4o")
            .messages(vec![
                ChatCompletionRequestMessage::User(async_openai::types::ChatCompletionRequestUserMessage {
                    content: async_openai::types::ChatCompletionRequestUserMessageContent::Text(prompt),
                    name: None,
                }),
            ])
            .temperature(0.7)
            .max_tokens(800u32)
            .build()?;
        
        let response = self.client.chat().create(request).await?;
        
        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.as_ref())
            .context("No response from OpenAI")?;
        
        let cert: CertificateText = serde_json::from_str(content)?;
        
        Ok(cert)
    }
    
    /// Generate affiliate marketing pitch
    pub async fn generate_affiliate_pitch(&self, product_type: &str, commission_rate: f32) -> Result<AffiliatePitch> {
        let prompt = format!(
            "Create a compelling affiliate marketing pitch for selling {}.\n\
            Commission rate: {}%\n\n\
            Include:\n\
            1. Catchy headline\n\
            2. 5 key benefits for affiliates\n\
            3. Strong call-to-action\n\
            4. Social proof statement\n\n\
            Return as JSON with keys: headline, benefits (array), call_to_action, social_proof",
            product_type, commission_rate * 100.0
        );
        
        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-4o")
            .messages(vec![
                ChatCompletionRequestMessage::User(async_openai::types::ChatCompletionRequestUserMessage {
                    content: async_openai::types::ChatCompletionRequestUserMessageContent::Text(prompt),
                    name: None,
                }),
            ])
            .temperature(0.8)
            .max_tokens(600u32)
            .build()?;
        
        let response = self.client.chat().create(request).await?;
        
        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.as_ref())
            .context("No response from OpenAI")?;
        
        let pitch: AffiliatePitch = serde_json::from_str(content)?;
        
        Ok(pitch)
    }
    
    /// Verify RWA asset documents using vision API
    pub async fn verify_rwa_document(&self, image_path: &Path, asset_type: &str) -> Result<bool> {
        // For now, simplified version
        // In production, use GPT-4 Vision to analyze document images
        
        tracing::info!("Verifying RWA document: {:?} (type: {})", image_path, asset_type);
        
        // TODO: Implement GPT-4 Vision document analysis
        // - Check for required fields (deed info, signatures, dates)
        // - Verify document authenticity markers
        // - Extract key metadata
        
        Ok(true) // Placeholder
    }
    
    /// Generate PoF certificate description
    pub async fn generate_pof_description(&self, amount_usd: f64, asset_type: &str) -> Result<String> {
        let prompt = format!(
            "Generate a professional Proof-of-Funds certificate description for:\n\
            - Amount: ${:.2}\n\
            - Asset Type: {}\n\n\
            The description should be formal, concise, and emphasize the verification by Unykorn L1 validators.\n\
            Return plain text, 2-3 sentences.",
            amount_usd, asset_type
        );
        
        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-4o")
            .messages(vec![
                ChatCompletionRequestMessage::User(async_openai::types::ChatCompletionRequestUserMessage {
                    content: async_openai::types::ChatCompletionRequestUserMessageContent::Text(prompt),
                    name: None,
                }),
            ])
            .temperature(0.5)
            .max_tokens(200u32)
            .build()?;
        
        let response = self.client.chat().create(request).await?;
        
        let content = response
            .choices
            .first()
            .and_then(|c| c.message.content.as_ref())
            .context("No response from OpenAI")?;
        
        Ok(content.trim().to_string())
    }
    
    /// Generate certificate image using DALL-E
    pub async fn generate_certificate_image(&self, tld: &str, tier: &str) -> Result<String> {
        let prompt = format!(
            "Create a professional, institutional-grade digital certificate for a .{} TLD ({} tier). \
            Dark theme with purple gradient (#667eea to #764ba2), blockchain aesthetic, \
            geometric patterns, holographic effects, premium feel. \
            No text needed, just the visual design.",
            tld, tier
        );
        
        let request = CreateImageRequestArgs::default()
            .prompt(prompt)
            .size(ImageSize::S1024x1024)
            .quality(ImageQuality::HD)
            .n(1u8)
            .build()?;
        
        let response = self.client.images().create(request).await?;
        
        let image_url = response
            .data
            .first()
            .and_then(|img| {
                match img.as_ref() {
                    async_openai::types::Image::Url { url, .. } => Some(url.clone()),
                    _ => None,
                }
            })
            .context("No image generated")?;
        
        Ok(image_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_suggest_tlds() {
        let service = OpenAIService::new().unwrap();
        let suggestions = service.suggest_tlds("AI", "automation, robots, agents", 3).await.unwrap();
        
        assert_eq!(suggestions.len(), 3);
        println!("TLD Suggestions: {:#?}", suggestions);
    }
    
    #[tokio::test]
    async fn test_generate_certificate() {
        let service = OpenAIService::new().unwrap();
        let cert = service.generate_certificate_text("agent", "0x1234...abcd", 1).await.unwrap();
        
        println!("Certificate: {:#?}", cert);
        assert!(!cert.title.is_empty());
    }
}
