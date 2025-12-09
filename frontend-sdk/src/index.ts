import axios, { AxiosInstance } from 'axios';
import EventEmitter from 'eventemitter3';

// ========== TYPES ==========

export interface TLDInfo {
  tld: string;
  name: string;
  description: string;
  category: string;
  asset_count: number;
}

export interface TLDConfig {
  tld: string;
  name: string;
  description: string;
  category: string;
  asset_types: AssetType[];
  metadata_schema: MetadataSchema;
  pricing_model: PricingModel;
  compliance_rules: ComplianceRules;
  features: Features;
  ui_config: UIConfig;
}

export interface AssetType {
  name: string;
  description: string;
  required_fields: string[];
  optional_fields: string[];
}

export interface MetadataSchema {
  fields: Record<string, FieldDefinition>;
}

export interface FieldDefinition {
  field_type: 'string' | 'number' | 'boolean' | 'date' | 'url' | 'ipfs' | 'address' | 'json';
  required: boolean;
  validation?: string;
  description: string;
}

export interface PricingModel {
  model_type: 'fixed' | 'oracle' | 'auction' | 'formula';
  base_price?: number;
  dynamic_pricing: boolean;
  oracle_required: boolean;
}

export interface ComplianceRules {
  kyc_required: boolean;
  accredited_only: boolean;
  jurisdictions: string[];
  max_holding?: number;
  transfer_restrictions: string[];
}

export interface Features {
  subdomain_support: boolean;
  vault_integration: boolean;
  stablecoin_minting: boolean;
  fractional_ownership: boolean;
  revenue_distribution: boolean;
}

export interface UIConfig {
  primary_color: string;
  icon: string;
  banner_image?: string;
  custom_css?: string;
}

export interface Asset {
  id: string;
  tld: string;
  asset_type: string;
  owner: string;
  metadata: Record<string, any>;
  ipfs_hash?: string;
  created_at: string;
  updated_at: string;
  status: 'active' | 'pending' | 'suspended' | 'burned';
}

export interface MintAssetRequest {
  asset_type: string;
  owner: string;
  metadata: Record<string, any>;
  signature: string;
}

export interface MintAssetResponse {
  asset_id: string;
  tld: string;
  ipfs_hash?: string;
}

export interface TransferAssetRequest {
  asset_id: string;
  from: string;
  to: string;
  signature: string;
}

export interface SearchAssetsQuery {
  asset_type?: string;
  owner?: string;
  status?: string;
  limit?: number;
  offset?: number;
}

export interface AssetVerification {
  asset_id: string;
  verified: boolean;
  owner: string;
  metadata_hash: string;
  ipfs_hash?: string;
  chain_verification: boolean;
}

export interface TLDStats {
  total_assets: number;
  active_assets: number;
  unique_owners: number;
  total_value: number;
  total_transactions: number;
}

// ========== TLD CLIENT ==========

export class TLDClient extends EventEmitter {
  private client: AxiosInstance;

  constructor(baseURL: string = 'http://localhost:3000') {
    super();
    this.client = axios.create({
      baseURL,
      timeout: 30000,
      headers: {
        'Content-Type': 'application/json',
      },
    });
  }

  /**
   * List all available TLDs
   */
  async listTLDs(): Promise<TLDInfo[]> {
    const response = await this.client.get<TLDInfo[]>('/api/tlds');
    return response.data;
  }

  /**
   * Get configuration for a specific TLD
   */
  async getTLDConfig(tld: string): Promise<TLDConfig> {
    const response = await this.client.get<TLDConfig>(`/api/${tld}/config`);
    return response.data;
  }

  /**
   * List assets in a TLD
   */
  async listAssets(tld: string, query?: SearchAssetsQuery): Promise<Asset[]> {
    const response = await this.client.get<Asset[]>(`/api/${tld}/assets`, {
      params: query,
    });
    return response.data;
  }

  /**
   * Get a specific asset by ID
   */
  async getAsset(tld: string, assetId: string): Promise<Asset> {
    const response = await this.client.get<Asset>(`/api/${tld}/assets/${assetId}`);
    return response.data;
  }

  /**
   * Mint a new asset in a TLD
   */
  async mintAsset(tld: string, request: MintAssetRequest): Promise<MintAssetResponse> {
    const response = await this.client.post<MintAssetResponse>(`/api/${tld}/mint`, request);
    this.emit('asset:minted', { tld, assetId: response.data.asset_id });
    return response.data;
  }

  /**
   * Transfer an asset to a new owner
   */
  async transferAsset(tld: string, request: TransferAssetRequest): Promise<void> {
    await this.client.post(`/api/${tld}/transfer`, request);
    this.emit('asset:transferred', { tld, assetId: request.asset_id, from: request.from, to: request.to });
  }

  /**
   * Search assets across a TLD
   */
  async searchAssets(tld: string, query: SearchAssetsQuery): Promise<Asset[]> {
    const response = await this.client.get<Asset[]>(`/api/${tld}/search`, {
      params: query,
    });
    return response.data;
  }

  /**
   * Verify an asset's authenticity
   */
  async verifyAsset(tld: string, assetId: string): Promise<AssetVerification> {
    const response = await this.client.get<AssetVerification>(`/api/${tld}/verify/${assetId}`);
    return response.data;
  }

  /**
   * Get statistics for a TLD
   */
  async getTLDStats(tld: string): Promise<TLDStats> {
    const response = await this.client.get<TLDStats>(`/api/${tld}/stats`);
    return response.data;
  }
}

// ========== CITIZEN ONBOARDING CLIENT ==========

export interface StartOnboardingRequest {
  wallet_address: string;
  jurisdiction: string;
  email?: string;
}

export interface StartOnboardingResponse {
  citizen_id: string;
  agreements_required: string[];
}

export interface UploadDocumentRequest {
  document_type: string;
  ipfs_hash: string;
}

export interface SignAgreementRequest {
  agreement_id: string;
  signature: string;
}

export interface VoiceSignatureRequest {
  phrase: string;
  audio_base64: string;
}

export interface VoiceSignatureResponse {
  voiceprint_hash: string;
  audio_ipfs_hash: string;
}

export interface CitizenDashboard {
  citizen_id: string;
  wallet_address: string;
  onboarding_status: string;
  created_at: string;
  balances: Array<{
    token_symbol: string;
    balance: number;
  }>;
  assets: Asset[];
  monthly_revenue: number;
  unread_messages: number;
}

export interface CitizenMessage {
  message_id: number;
  from_citizen: string;
  to_citizen: string;
  subject?: string;
  body: string;
  sent_at: string;
  read_at?: string;
}

export interface SendMessageRequest {
  to_citizen: string;
  subject?: string;
  body: string;
}

export class CitizenClient extends EventEmitter {
  private client: AxiosInstance;

  constructor(baseURL: string = 'http://localhost:8889') {
    super();
    this.client = axios.create({
      baseURL,
      timeout: 30000,
      headers: {
        'Content-Type': 'application/json',
      },
    });
  }

  /**
   * Start the citizen onboarding process
   */
  async startOnboarding(request: StartOnboardingRequest): Promise<StartOnboardingResponse> {
    const response = await this.client.post<StartOnboardingResponse>('/onboarding/start', request);
    this.emit('onboarding:started', { citizenId: response.data.citizen_id });
    return response.data;
  }

  /**
   * Upload a document (KYC, proof of address, etc.)
   */
  async uploadDocument(citizenId: string, request: UploadDocumentRequest): Promise<void> {
    await this.client.post(`/onboarding/${citizenId}/upload-document`, request);
    this.emit('document:uploaded', { citizenId, documentType: request.document_type });
  }

  /**
   * Sign a required agreement
   */
  async signAgreement(citizenId: string, request: SignAgreementRequest): Promise<void> {
    await this.client.post(`/onboarding/${citizenId}/sign-agreement`, request);
    this.emit('agreement:signed', { citizenId, agreementId: request.agreement_id });
  }

  /**
   * Record voice signature for biometric authentication
   */
  async recordVoiceSignature(citizenId: string, request: VoiceSignatureRequest): Promise<VoiceSignatureResponse> {
    const response = await this.client.post<VoiceSignatureResponse>(
      `/onboarding/${citizenId}/voice-signature`,
      request
    );
    this.emit('voice:recorded', { citizenId });
    return response.data;
  }

  /**
   * Complete the onboarding process
   */
  async completeOnboarding(citizenId: string): Promise<void> {
    await this.client.post(`/onboarding/${citizenId}/complete`);
    this.emit('onboarding:completed', { citizenId });
  }

  /**
   * Get citizen dashboard data
   */
  async getDashboard(citizenId: string): Promise<CitizenDashboard> {
    const response = await this.client.get<CitizenDashboard>(`/citizen/${citizenId}/dashboard`);
    return response.data;
  }

  /**
   * Get citizen messages
   */
  async getMessages(citizenId: string): Promise<CitizenMessage[]> {
    const response = await this.client.get<CitizenMessage[]>(`/citizen/${citizenId}/messages`);
    return response.data;
  }

  /**
   * Send a message to another citizen
   */
  async sendMessage(citizenId: string, request: SendMessageRequest): Promise<void> {
    await this.client.post(`/citizen/${citizenId}/send-message`, request);
    this.emit('message:sent', { citizenId, to: request.to_citizen });
  }
}

// ========== UNIFIED CLIENT ==========

export class UnykornClient {
  public tld: TLDClient;
  public citizen: CitizenClient;

  constructor(config?: { tldBaseURL?: string; citizenBaseURL?: string }) {
    this.tld = new TLDClient(config?.tldBaseURL);
    this.citizen = new CitizenClient(config?.citizenBaseURL);
  }
}

// ========== EXPORTS ==========

export default UnykornClient;
