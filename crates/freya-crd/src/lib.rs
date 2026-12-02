//! Freya CRD types for `freya.dataknife.ai/v1alpha1`.

use kube::CustomResource;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const API_GROUP: &str = "freya.dataknife.ai";
pub const API_VERSION: &str = "v1alpha1";

/// Image reference for Freya components.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImageRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_policy: Option<String>,
}

/// Reference to a Secret key holding credentials.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SecretKeyRef {
    pub name: String,
    #[serde(default = "default_api_key_key")]
    pub key: String,
}

fn default_api_key_key() -> String {
    "apiKey".into()
}

fn default_api_token_key() -> String {
    "token".into()
}

/// Secret key for the machine API bearer. Defaults to `token`, matching the generated Secret.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApiTokenSecretRef {
    pub name: String,
    #[serde(default = "default_api_token_key")]
    pub key: String,
}

impl From<ApiTokenSecretRef> for SecretKeyRef {
    fn from(v: ApiTokenSecretRef) -> Self {
        Self {
            name: v.name,
            key: v.key,
        }
    }
}

/// Default Secret key name for Civitai tokens.
pub fn default_civitai_key() -> String {
    "apiKey".into()
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenRouterSpec {
    pub secret_ref: SecretKeyRef,
    /// Default chat / plan model id. `auto` = Freya internal Auto (not `openrouter/auto`).
    #[serde(default = "default_chat_model")]
    pub chat_model: String,
    /// Default cloud image model id. `auto` = Freya router / Flux NL default.
    #[serde(default = "default_image_model")]
    pub image_model: String,
    /// Freya-owned light intent router model. `auto` = Llama 3.1 8B-class (dolphin3 spirit).
    #[serde(default = "default_router_model")]
    pub router_model: String,
    #[serde(default = "default_openrouter_base")]
    pub base_url: String,
}

fn default_chat_model() -> String {
    "auto".into()
}

fn default_image_model() -> String {
    "auto".into()
}

fn default_router_model() -> String {
    "auto".into()
}

fn default_openrouter_base() -> String {
    "https://openrouter.ai/api/v1".into()
}

impl Default for OpenRouterSpec {
    fn default() -> Self {
        Self {
            secret_ref: SecretKeyRef {
                name: "freya-openrouter".into(),
                key: default_api_key_key(),
            },
            chat_model: default_chat_model(),
            image_model: default_image_model(),
            router_model: default_router_model(),
            base_url: default_openrouter_base(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ChatBackendKind {
    #[default]
    Openrouter,
    Vllm,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatBackendSpec {
    #[serde(default)]
    pub kind: ChatBackendKind,
    /// When kind=vllm, OpenAI-compatible base URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IngressSpec {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// TLS Secret in the Studio namespace (e.g. `wildcard-dataknife-net-tls`).
    /// Fleet pattern: same Let's Encrypt `*.dataknife.net` secret synced to
    /// `kube-system` as the ingress default cert; copy into this namespace when
    /// setting `tlsSecretName`. Omit to rely on the controller default cert only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_secret_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StorageSpec {
    #[serde(default = "default_gallery_size")]
    pub gallery_size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_class_name: Option<String>,
    /// PVC access mode for the gallery volume. Default `ReadWriteMany` so api can scale.
    /// Existing RWO claims cannot change mode in place — replace/migrate the PVC first.
    #[serde(default = "default_gallery_access_mode")]
    pub gallery_access_mode: String,
}

fn default_gallery_size() -> String {
    "20Gi".into()
}

fn default_gallery_access_mode() -> String {
    "ReadWriteMany".into()
}

impl Default for StorageSpec {
    fn default() -> Self {
        Self {
            gallery_size: default_gallery_size(),
            storage_class_name: None,
            gallery_access_mode: default_gallery_access_mode(),
        }
    }
}

/// Studio PDB settings. Budgets are auto-created when a component’s desired replicas ≥ 2.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudioPodDisruptionBudgetSpec {
    /// Minimum available pods during voluntary disruption. Default 1.
    #[serde(default = "default_pdb_min_available")]
    pub min_available: i32,
}

fn default_pdb_min_available() -> i32 {
    1
}

impl Default for StudioPodDisruptionBudgetSpec {
    fn default() -> Self {
        Self {
            min_available: default_pdb_min_available(),
        }
    }
}

/// Per-component HorizontalPodAutoscaler owned by the operator.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComponentAutoscalingSpec {
    #[serde(default)]
    pub enabled: bool,
    /// Defaults to the component’s resolved replica count when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_replicas: Option<i32>,
    /// Defaults to `max(minReplicas * 2, minReplicas + 2)` when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_replicas: Option<i32>,
    /// Target average CPU utilization (%). Default 70.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_cpu_utilization_percentage: Option<i32>,
}

/// Operator-owned autoscaling for Studio Deployments.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutoscalingSpec {
    #[serde(default)]
    pub api: ComponentAutoscalingSpec,
    #[serde(default)]
    pub ui: ComponentAutoscalingSpec,
    #[serde(default)]
    pub mcp: ComponentAutoscalingSpec,
}

/// Optional Civitai credentials for automated model/LoRA installs (never inline the key).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CivitaiSpec {
    /// Secret holding the Civitai API token (create from UI or `kubectl create secret`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_ref: Option<SecretKeyRef>,
}

/// Optional Hugging Face token for gated checkpoints.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_ref: Option<SecretKeyRef>,
}

/// Namespaced Freya studio: API + UI + gallery + optional MCP.
#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "freya.dataknife.ai",
    version = "v1alpha1",
    kind = "FreyaStudio",
    plural = "freyastudios",
    shortname = "fstudio",
    namespaced,
    status = "FreyaStudioStatus",
    printcolumn = r#"{"name":"Phase","type":"string","jsonPath":".status.phase"}"#,
    printcolumn = r#"{"name":"Age","type":"date","jsonPath":".metadata.creationTimestamp"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct FreyaStudioSpec {
    #[serde(default)]
    pub open_router: OpenRouterSpec,
    /// Civitai API key for browsing/installing LoRAs & checkpoints onto workers.
    #[serde(default)]
    pub civitai: CivitaiSpec,
    #[serde(default)]
    pub hugging_face: HuggingFaceSpec,
    #[serde(default)]
    pub chat_backend: ChatBackendSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_image: Option<ImageRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_image: Option<ImageRef>,
    /// MCP Streamable HTTP server image (defaults to harbor freya-mcp).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_image: Option<ImageRef>,
    /// Deploy Freya MCP (`{name}-mcp`) and Ingress path `/mcp`. Default true.
    #[serde(default = "default_mcp_enabled")]
    pub mcp_enabled: bool,
    #[serde(default)]
    pub storage: StorageSpec,
    #[serde(default)]
    pub ingress: IngressSpec,
    /// Optional FreyaDiffusionWorker name in the same namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diffusion_worker_ref: Option<String>,
    /// Secret holding `FREYA_API_TOKEN` for the API (machine bearer for MCP/worker/UI after login).
    /// When unset and `generateAdminSecrets` is true, the operator creates `{name}-api-token`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_token_secret_ref: Option<ApiTokenSecretRef>,
    /// Game-operator style: ensure an admin login Secret (`username` + `admin-password`)
    /// and, when `apiTokenSecretRef` is unset, an API bearer Secret. Default true.
    #[serde(default = "default_generate_admin_secrets")]
    pub generate_admin_secrets: bool,
    /// BYO admin credentials Secret (keys: `admin-password` required, `username` optional → `admin`).
    /// Used when `generateAdminSecrets` is false, or as the target name when generating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_credentials_secret_ref: Option<LocalObjectRef>,
    /// Legacy shared replica count. Used when a per-component field is omitted. Default 2 (HA).
    #[serde(default = "default_replicas")]
    pub replicas: i32,
    /// API Deployment replicas. Omit to fall back to `replicas`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_replicas: Option<i32>,
    /// UI Deployment replicas. Omit to fall back to `replicas`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_replicas: Option<i32>,
    /// MCP Deployment replicas (when `mcpEnabled`). Omit to fall back to `replicas`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_replicas: Option<i32>,
    /// PDB knobs. Budgets are auto-enabled when a component’s desired replicas ≥ 2.
    #[serde(default)]
    pub pod_disruption_budget: StudioPodDisruptionBudgetSpec,
    /// Operator-owned HorizontalPodAutoscalers for api / ui / mcp.
    #[serde(default)]
    pub autoscaling: AutoscalingSpec,
}

impl FreyaStudioSpec {
    /// Resolve component replicas: per-component override → legacy `replicas` → at least 1.
    pub fn resolve_replicas(&self, specific: Option<i32>) -> i32 {
        specific.unwrap_or(self.replicas).max(1)
    }

    pub fn resolved_api_replicas(&self) -> i32 {
        self.resolve_replicas(self.api_replicas)
    }

    pub fn resolved_ui_replicas(&self) -> i32 {
        self.resolve_replicas(self.ui_replicas)
    }

    pub fn resolved_mcp_replicas(&self) -> i32 {
        self.resolve_replicas(self.mcp_replicas)
    }

    pub fn gallery_access_mode(&self) -> &str {
        let mode = self.storage.gallery_access_mode.trim();
        if mode.is_empty() {
            "ReadWriteMany"
        } else {
            mode
        }
    }

    /// Upper bound of api pod count the operator may schedule (HPA max when enabled).
    pub fn api_scale_ceiling(&self) -> i32 {
        let fixed = self.resolved_api_replicas();
        if self.autoscaling.api.enabled {
            let min = self
                .autoscaling
                .api
                .min_replicas
                .unwrap_or(fixed)
                .max(1);
            self.autoscaling
                .api
                .max_replicas
                .unwrap_or_else(|| (min * 2).max(min + 2))
                .max(min)
        } else {
            fixed
        }
    }

    /// True when more than one api pod may run — gallery must be shareable (RWX).
    pub fn requires_shared_gallery(&self) -> bool {
        self.api_scale_ceiling() > 1
    }
}

/// Namespaced Secret reference (name only) — mirrors game-operator `credentialsSecretRef`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalObjectRef {
    pub name: String,
}

/// Secret key for the Studio admin password (game-operator convention).
pub const SECRET_KEY_ADMIN_PASSWORD: &str = "admin-password";
/// Secret key for the Studio admin username (default `admin` when absent).
pub const SECRET_KEY_ADMIN_USERNAME: &str = "username";
/// Secret key for the machine API bearer.
pub const SECRET_KEY_API_TOKEN: &str = "token";

fn default_generate_admin_secrets() -> bool {
    true
}

fn default_mcp_enabled() -> bool {
    true
}

fn default_replicas() -> i32 {
    2
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreyaStudioStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_endpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_endpoint: Option<String>,
    /// In-cluster MCP Streamable HTTP base, e.g. `http://freya-mcp.freya.svc:8090/mcp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_endpoint: Option<String>,
    /// Secret holding admin login (`username` + `admin-password`). Never includes the password.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_credentials_secret_name: Option<String>,
    /// True when the operator generated (or filled) the admin credentials Secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_credentials_generated: Option<bool>,
    /// Secret holding the machine API bearer (`token` key).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_token_secret_name: Option<String>,
    /// Live gallery PVC access mode (immutable once created).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gallery_access_mode: Option<String>,
    /// Set when desired `spec.storage.galleryAccessMode` differs from the live PVC
    /// (e.g. migrate RWO → RWX before api HA). Cleared when they match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gallery_migrate_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_generation: Option<i64>,
}

/// Generation backend selection.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum GenerationBackend {
    #[default]
    Auto,
    Openrouter,
    Local,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LoraRef {
    pub name: String,
    #[serde(default = "default_lora_scale")]
    pub scale: f32,
}

fn default_lora_scale() -> f32 {
    1.0
}

/// Declarative image generation request.
#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "freya.dataknife.ai",
    version = "v1alpha1",
    kind = "FreyaGeneration",
    plural = "freyagenerations",
    shortname = "fgen",
    namespaced,
    status = "FreyaGenerationStatus",
    printcolumn = r#"{"name":"Phase","type":"string","jsonPath":".status.phase"}"#,
    printcolumn = r#"{"name":"Backend","type":"string","jsonPath":".status.backend"}"#,
    printcolumn = r#"{"name":"Age","type":"date","jsonPath":".metadata.creationTimestamp"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct FreyaGenerationSpec {
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    /// `off` | `on` | `auto`
    #[serde(default = "default_enhance")]
    pub enhance: String,
    #[serde(default)]
    pub backend: GenerationBackend,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loras: Vec<LoraRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// FreyaStudio that owns API routing (same namespace).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studio_ref: Option<String>,
}

fn default_enhance() -> String {
    "auto".into()
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreyaGenerationStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enhanced_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Curated style pack (Civitai-inspired metadata, not weight hosting by itself).
#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "freya.dataknife.ai",
    version = "v1alpha1",
    kind = "FreyaStyle",
    plural = "freyastyles",
    shortname = "fstyle",
    namespaced,
    status = "FreyaStyleStatus"
)]
#[serde(rename_all = "camelCase")]
pub struct FreyaStyleSpec {
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub example_prompt: String,
    #[serde(default)]
    pub backend: GenerationBackend,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_router_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_checkpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loras: Vec<LoraRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_words: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended_size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreyaStyleStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DiffusionEngine {
    #[default]
    #[serde(rename = "vllm-omni")]
    VllmOmni,
    #[serde(rename = "sglang")]
    Sglang,
}

/// Where the diffusion / LoRA engine runs.
///
/// CRD enum values are lowercase (`incluster`, `external`). The `inCluster` alias
/// is accepted by Rust serde for convenience; kubectl/OpenAPI only allow `incluster`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum WorkerPlacement {
    /// Operator creates a GPU Deployment in-cluster.
    #[default]
    #[serde(alias = "inCluster")]
    InCluster,
    /// Reach a remote physical (or other) host Freya already can HTTP to.
    External,
}

/// Optional GPU worker for local SD / LoRA (vLLM-Omni by default).
///
/// Placement:
/// - `external` (**recommended**) — point `externalEndpoint` at the GPU host running
///   `freya-local-worker` / vLLM-Omni (or compatible `/v1/images/generations` + LoRA install).
///   Studio stays in-cluster; the worker stays out-of-cluster via URL.
/// - `incluster` (optional) — operator deploys the engine only when the cluster has GPUs.
#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "freya.dataknife.ai",
    version = "v1alpha1",
    kind = "FreyaDiffusionWorker",
    plural = "freyadiffusionworkers",
    shortname = "fdiff",
    namespaced,
    status = "FreyaDiffusionWorkerStatus",
    printcolumn = r#"{"name":"Phase","type":"string","jsonPath":".status.phase"}"#,
    printcolumn = r#"{"name":"Engine","type":"string","jsonPath":".spec.engine"}"#,
    printcolumn = r#"{"name":"Placement","type":"string","jsonPath":".spec.placement"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct FreyaDiffusionWorkerSpec {
    #[serde(default)]
    pub placement: WorkerPlacement,
    /// Required when `placement: external` — e.g. `http://gpu-box.lan:8091`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_endpoint: Option<String>,
    #[serde(default)]
    pub engine: DiffusionEngine,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageRef>,
    /// HuggingFace / local model id passed to the engine (in-cluster).
    #[serde(default = "default_local_model")]
    pub model: String,
    #[serde(default = "default_gpu_count")]
    pub gpu_count: i32,
    #[serde(default = "default_models_size")]
    pub models_pvc_size: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_class_name: Option<String>,
    #[serde(default = "default_worker_port")]
    pub port: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_selector: Option<std::collections::BTreeMap<String, String>>,
    /// Optional admin/API token Secret for remote LoRA install + generate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_secret_ref: Option<SecretKeyRef>,
}

fn default_local_model() -> String {
    "stabilityai/stable-diffusion-xl-base-1.0".into()
}

fn default_gpu_count() -> i32 {
    1
}

fn default_models_size() -> String {
    "100Gi".into()
}

fn default_worker_port() -> i32 {
    8091
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreyaDiffusionWorkerStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

/// Declarative model/LoRA download into a worker PVC.
#[derive(CustomResource, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "freya.dataknife.ai",
    version = "v1alpha1",
    kind = "FreyaModelAsset",
    plural = "freyamodelassets",
    shortname = "fasset",
    namespaced,
    status = "FreyaModelAssetStatus",
    printcolumn = r#"{"name":"Phase","type":"string","jsonPath":".status.phase"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct FreyaModelAssetSpec {
    /// `huggingface` | `civitai` | `url`
    pub source: String,
    pub url: String,
    /// Relative path under the worker models PVC (e.g. `loras/my.safetensors`).
    pub dest_path: String,
    pub worker_ref: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret_ref: Option<SecretKeyRef>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreyaModelAssetStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use kube::CustomResourceExt;

    #[test]
    fn studio_crd_has_group() {
        let crd = FreyaStudio::crd();
        assert_eq!(crd.spec.group, API_GROUP);
    }

    #[test]
    fn all_crds_render() {
        let _ = FreyaStudio::crd();
        let _ = FreyaGeneration::crd();
        let _ = FreyaStyle::crd();
        let _ = FreyaDiffusionWorker::crd();
        let _ = FreyaModelAsset::crd();
    }

    #[test]
    fn studio_ha_defaults() {
        let spec: FreyaStudioSpec = serde_json::from_value(serde_json::json!({
            "openRouter": { "secretRef": { "name": "or" } }
        }))
        .expect("deserialize");
        assert_eq!(spec.replicas, 2);
        assert_eq!(spec.resolved_api_replicas(), 2);
        assert_eq!(spec.resolved_ui_replicas(), 2);
        assert_eq!(spec.resolved_mcp_replicas(), 2);
        assert_eq!(spec.gallery_access_mode(), "ReadWriteMany");
        assert_eq!(spec.pod_disruption_budget.min_available, 1);
        assert!(spec.requires_shared_gallery());
    }

    #[test]
    fn studio_per_component_override() {
        let spec: FreyaStudioSpec = serde_json::from_value(serde_json::json!({
            "openRouter": { "secretRef": { "name": "or" } },
            "replicas": 2,
            "apiReplicas": 3,
            "uiReplicas": 1
        }))
        .expect("deserialize");
        assert_eq!(spec.resolved_api_replicas(), 3);
        assert_eq!(spec.resolved_ui_replicas(), 1);
        assert_eq!(spec.resolved_mcp_replicas(), 2);
    }

    #[test]
    fn rwo_single_api_skips_shared_gallery_requirement() {
        let spec: FreyaStudioSpec = serde_json::from_value(serde_json::json!({
            "openRouter": { "secretRef": { "name": "or" } },
            "apiReplicas": 1,
            "uiReplicas": 2,
            "mcpReplicas": 2,
            "storage": { "galleryAccessMode": "ReadWriteOnce" }
        }))
        .expect("deserialize");
        assert!(!spec.requires_shared_gallery());
        assert_eq!(spec.gallery_access_mode(), "ReadWriteOnce");
    }

    #[test]
    fn hpa_max_requires_shared_gallery() {
        let spec: FreyaStudioSpec = serde_json::from_value(serde_json::json!({
            "openRouter": { "secretRef": { "name": "or" } },
            "apiReplicas": 1,
            "autoscaling": {
                "api": { "enabled": true, "minReplicas": 1, "maxReplicas": 4 }
            }
        }))
        .expect("deserialize");
        assert_eq!(spec.api_scale_ceiling(), 4);
        assert!(spec.requires_shared_gallery());
    }
}
