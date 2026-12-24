/*
 * incident.io
 *
 * This is the API reference for incident.io.  It documents available API endpoints, provides examples of how to use it, and instructions around things like authentication and error handling.  The API is hosted at:  - https://api.incident.io/  And you will need to create an API key via your [incident.io dashboard](https://app.incident.io/settings/api-keys) to make requests.  # Making requests  Here are the key concepts required to make requests to the incident.io API.  ## Authentication  For all requests made to the incident.io API, you'll need an API key.  To create an API key, head to the incident dashboard and visit [API keys](https://app.incident.io/settings/api-keys). When you create the key, you'll be able to choose what actions it can take for your account: choose carefully, as those roles can only be set when you first create the key. We'll only show you the token once, so make sure you store it somewhere safe.  API keys are global to your incident.io account, and can be managed by anyone who has the right permissions. We display the user that created the API key, and the API key will remain valid if that user becomes deactivated.  Once you have the key, you should make requests to the API that set the `Authorization` request header using a \"Bearer\" authentication scheme:  ``` Authorization: Bearer <YOUR_API_KEY> ```  ## Rate Limits  The incident.io API enforces rate limits to ensure consistent performance for all users.  The default rate limit is 1200 requests/minute per API key. This limit applies to most endpoints across the API.  Limits are token buckets that refill continuously rather than resetting on a fixed window boundary. The default bucket holds 1200 requests and refills at 20 per second, so you can burst up to the full bucket and then sustain 20 requests/second indefinitely. There is no boundary at which your quota resets to full in one step.  Some endpoints have lower rate limits, particularly those that interact with external third-party systems that impose their own limitations. These specific limits vary by endpoint.  ### Rate limit headers  Responses to requests authenticated with an API key carry your current allowance, so you can pace yourself rather than waiting to be throttled:  ``` X-RateLimit-Limit: 60, 1200;window=60, 60;window=60 X-RateLimit-Remaining: 59 X-RateLimit-Used: 1 X-RateLimit-Reset: 1785173199 ```  | Header | Meaning | | --- | --- | | `X-RateLimit-Limit` | The quota that binds this request, followed by every limit that applied and the window it applies over | | `X-RateLimit-Remaining` | Requests you can make right now against the binding limit | | `X-RateLimit-Used` | Requests you have spent against it | | `X-RateLimit-Reset` | Unix timestamp (seconds) at which that limit will be back to full |  More than one limit can apply to a request: your API key's overall limit, and for some endpoints a lower limit of their own. `X-RateLimit-Limit` lists all of them, each with its window, so `1200;window=60` means 1200 requests per minute. Because our limits refill continuously rather than resetting on a boundary, that window is what tells you the rate you can sustain: 1200 per 60 seconds is 20 requests/second indefinitely.  `Remaining`, `Used` and `Reset` describe whichever limit has the least allowance left, since that is the one you will hit first.  `X-RateLimit-Remaining` may lag by a small number of requests under high concurrency, and can move by more than the requests you made, because limits scoped to your whole organisation are shared with your other API keys.  Headers are omitted rather than guessed if we cannot determine your allowance for a request.  ### Exceeding a rate limit  When you exceed a rate limit the API responds with `429 Too Many Requests` and a `Retry-After` header giving the number of seconds to wait:  ``` X-RateLimit-Limit: 1200, 1200;window=60 X-RateLimit-Remaining: 0 X-RateLimit-Used: 1200 X-RateLimit-Reset: 1785173199 Retry-After: 1 ```  Prefer `Retry-After` over `X-RateLimit-Reset` when deciding how long to back off. `Retry-After` is when a single request will succeed; `X-RateLimit-Reset` is the later point at which your whole allowance has returned. It is a duration rather than a timestamp, so it does not depend on your clock agreeing with ours.  The 429 also carries a JSON body with the same information:  ```json {     \"type\": \"too_many_requests\",     \"status\": 429,     \"request_id\": \"b839a403-7704-41c1-bf6a-39a2d68caefa\",     \"rate_limit\": {         \"name\": \"api_key_name\",         \"limit\": 1200,         \"remaining\": 0,         \"retry_after\": \"2025-04-17T11:17:18Z\"     },     \"errors\": [         {             \"code\": \"too_many_requests\",             \"message\": \"Too many requests hit the API too quickly. We recommend an exponential backoff of your requests.\"         }     ] } ```  The response includes: * The name of the API key (`name`) * The bucket limit (`limit`) * The number of requests remaining (`remaining`) * When you can retry requests (`retry_after`), as an RFC3339 timestamp  ## Errors  We use standard HTTP response codes to indicate the status or failure of API requests.  The API response body will be JSON, and contain more detailed information on the nature of the error.  An example error when a request is made without an API key:  ```json {   \"type\": \"authentication_error\",   \"status\": 401,   \"request_id\": \"8e3cc412-b49d-4957-9073-2c19d2c61804\",   \"errors\": [     {       \"code\": \"missing_authorization_material\",       \"message\": \"No authorization material provided in request\"     }   ] } ```  Note that the error:  - Contains the HTTP status (`401`) - References the type of error (`authentication_error`) - Includes a `request_id` that can be provided to incident.io support to help  debug questions with your API request - Provides a list of individual errors, which go into detail about why the error  occurred  The most common error will be a 422 Validation Error, which is returned when the request was rejected due to failing validations.  These errors look like this:  ```json {   \"type\": \"validation_error\",   \"status\": 422,   \"request_id\": \"631766c4-4afd-4803-997c-cd700928fa4b\",   \"errors\": [     {       \"code\": \"is_required\",       \"message\": \"A severity is required to open an incident\",       \"source\": {         \"field\": \"severity_id\"       }     }   ] } ```  This error is caused by not providing a severity identifier, which should be at the `severity_id` field of the request payload. Errors like these can be mapped to forms, should you be integrating with the API from a user-interface.  ## Compatibility  We won't make breaking changes to existing API services or endpoints, but will expect integrators to upgrade themselves to the latest API endpoints within 3 months of us deprecating the old service.  We will make changes that are considered backwards compatible, which include:  - Adding new API endpoints and services - Adding new properties to responses from existing API endpoints - Reordering properties returned from existing API endpoints - Adding optional request parameters to existing API endpoints - Altering the format or length of IDs - Adding new values to enums  It is important that clients are robust to these changes, to ensure reliable integrations.  As an example, if you are generating a client using an openapi-generator, ensure the generated client is configured to support unknown enum values, often configured via the `enumUnknownDefaultCase` parameter.  When breaking changes are unavoidable, we'll create a new service version on a separate path, and run them in parallel.  For example:  - https://api.incident.io/v1/incidents - https://api.incident.io/v2/incidents  For any questions, email support@incident.io.
 *
 * The version of the OpenAPI document: 1.0.0
 *
 * Generated by: https://openapi-generator.tech
 */

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKeysCreatePayloadV1 {
    /// Freeform notes about the API key
    #[serde(rename = "comments", skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// When the API key stops working. Leave it out for a key that never expires. It must be in the future and within your organization's maximum lifetime for API keys.
    #[serde(rename = "expires_at", skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// Human-readable name for the new API key
    #[serde(rename = "name")]
    pub name: String,
    /// Account-level roles to assign to the API key. These roles apply across the entire account, not scoped to specific teams. Pass an empty array if no account-level roles are needed.
    #[serde(rename = "role_names")]
    pub role_names: Vec<RoleNames>,
    /// IDs of teams to scope the `team_role_names` to. If provided, `team_role_names` must also be a non-empty array, and vice versa. Pass an empty array if the key should not be scoped to any teams.
    #[serde(rename = "team_ids")]
    pub team_ids: Vec<String>,
    /// Roles to grant for the teams specified in `team_ids`. If provided, `team_ids` must also be a non-empty array, and vice versa. Pass an empty array if no team-level roles are needed.
    #[serde(rename = "team_role_names")]
    pub team_role_names: Vec<TeamRoleNames>,
}

impl ApiKeysCreatePayloadV1 {
    pub fn new(
        name: impl Into<String>,
        role_names: Vec<RoleNames>,
        team_ids: Vec<String>,
        team_role_names: Vec<TeamRoleNames>,
    ) -> ApiKeysCreatePayloadV1 {
        ApiKeysCreatePayloadV1 {
            comments: None,
            expires_at: None,
            name: name.into(),
            role_names,
            team_ids,
            team_role_names,
        }
    }
}
/// Account-level roles to assign to the API key. These roles apply across the entire account, not scoped to specific teams. Pass an empty array if no account-level roles are needed.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RoleNames {
    #[serde(rename = "viewer")]
    Viewer,
    #[serde(rename = "incident_creator")]
    IncidentCreator,
    #[serde(rename = "incident_editor")]
    IncidentEditor,
    #[serde(rename = "manage_settings")]
    ManageSettings,
    #[serde(rename = "glossary_entries_manage")]
    GlossaryEntriesManage,
    #[serde(rename = "global_access")]
    GlobalAccess,
    #[serde(rename = "catalog_viewer")]
    CatalogViewer,
    #[serde(rename = "catalog_editor")]
    CatalogEditor,
    #[serde(rename = "incident_memberships_editor")]
    IncidentMembershipsEditor,
    #[serde(rename = "schedules_editor")]
    SchedulesEditor,
    #[serde(rename = "schedules_reader")]
    SchedulesReader,
    #[serde(rename = "schedule_overrides_editor")]
    ScheduleOverridesEditor,
    #[serde(rename = "workflows_editor")]
    WorkflowsEditor,
    #[serde(rename = "workflows_viewer")]
    WorkflowsViewer,
    #[serde(rename = "private_workflows_editor")]
    PrivateWorkflowsEditor,
    #[serde(rename = "private_escalation_workflows_editor")]
    PrivateEscalationWorkflowsEditor,
    #[serde(rename = "on_call_editor")]
    OnCallEditor,
    #[serde(rename = "on_call_viewer")]
    OnCallViewer,
    #[serde(rename = "escalation_creator")]
    EscalationCreator,
    #[serde(rename = "post_incident_flow_opt_out")]
    PostIncidentFlowOptOut,
    #[serde(rename = "security_settings_editor")]
    SecuritySettingsEditor,
    #[serde(rename = "investigation_download")]
    InvestigationDownload,
    #[serde(rename = "team_memberships_manage")]
    TeamMembershipsManage,
    #[serde(rename = "status_page_publisher")]
    StatusPagePublisher,
    #[serde(rename = "status_page_viewer")]
    StatusPageViewer,
    #[serde(rename = "postmortems_manage")]
    PostmortemsManage,
    #[serde(rename = "api_keys_manage")]
    ApiKeysManage,
    #[serde(rename = "notification_methods_manage")]
    NotificationMethodsManage,
    #[serde(rename = "notification_methods_unredacted_viewer")]
    NotificationMethodsUnredactedViewer,
    #[serde(rename = "incident_workload_viewer")]
    IncidentWorkloadViewer,
    #[serde(rename = "incident_workload_private_viewer")]
    IncidentWorkloadPrivateViewer,
    #[serde(rename = "act_on_behalf_of_users")]
    ActOnBehalfOfUsers,
    #[serde(rename = "secrets_manage")]
    SecretsManage,
    #[serde(rename = "secrets_use")]
    SecretsUse,
    #[serde(rename = "call_transcripts_viewer")]
    CallTranscriptsViewer,
    #[serde(rename = "heartbeats_ping")]
    HeartbeatsPing,
    #[serde(rename = "telemetry_query_restricted")]
    TelemetryQueryRestricted,
    #[serde(rename = "telemetry_data_source_update")]
    TelemetryDataSourceUpdate,
    #[serde(rename = "policies_viewer")]
    PoliciesViewer,
    #[serde(rename = "policy_findings_manage")]
    PolicyFindingsManage,
    #[serde(rename = "private_policies_editor")]
    PrivatePoliciesEditor,
    #[serde(rename = "pay_reports_viewer")]
    PayReportsViewer,
    #[serde(rename = "pay_reports_editor")]
    PayReportsEditor,
    #[serde(rename = "pay_configs_viewer")]
    PayConfigsViewer,
    #[serde(rename = "pay_configs_editor")]
    PayConfigsEditor,
    #[serde(rename = "investigations_editor")]
    InvestigationsEditor,
    #[serde(rename = "telemetry_viewer")]
    TelemetryViewer,
    #[serde(rename = "documents_viewer")]
    DocumentsViewer,
    #[serde(rename = "user_sessions_revoke")]
    UserSessionsRevoke,
    #[serde(rename = "users_viewer")]
    UsersViewer,
    #[serde(rename = "access_control_manage")]
    AccessControlManage,
    #[serde(rename = "access_groups_manage")]
    AccessGroupsManage,
    #[serde(rename = "access_grants_manage")]
    AccessGrantsManage,
    #[serde(rename = "agent_principals_manage")]
    AgentPrincipalsManage,
    #[serde(rename = "audit_logs_viewer")]
    AuditLogsViewer,
    #[serde(rename = "incident_alerts_link")]
    IncidentAlertsLink,
    #[serde(rename = "post_incident_tasks_editor")]
    PostIncidentTasksEditor,
    #[serde(rename = "read_connector_tools_use")]
    ReadConnectorToolsUse,
    #[serde(rename = "connector_tools_use")]
    ConnectorToolsUse,
    #[serde(rename = "code_viewer")]
    CodeViewer,
    /// A value this build of the SDK does not know about.
    ///
    /// The API adds enum values as a backwards-compatible change. This holds
    /// the value verbatim and serializes back to it unchanged, so writing back
    /// a resource you read does not discard it.
    #[serde(untagged)]
    Unknown(String),
}

impl Default for RoleNames {
    fn default() -> RoleNames {
        Self::Viewer
    }
}
/// Roles to grant for the teams specified in `team_ids`. If provided, `team_ids` must also be a non-empty array, and vice versa. Pass an empty array if no team-level roles are needed.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TeamRoleNames {
    #[serde(rename = "catalog_editor")]
    CatalogEditor,
    #[serde(rename = "schedules_editor")]
    SchedulesEditor,
    #[serde(rename = "schedules_reader")]
    SchedulesReader,
    #[serde(rename = "schedule_overrides_editor")]
    ScheduleOverridesEditor,
    #[serde(rename = "on_call_editor")]
    OnCallEditor,
    #[serde(rename = "escalation_creator")]
    EscalationCreator,
    #[serde(rename = "api_keys_manage")]
    ApiKeysManage,
    #[serde(rename = "workflows_editor")]
    WorkflowsEditor,
    #[serde(rename = "private_workflows_editor")]
    PrivateWorkflowsEditor,
    #[serde(rename = "secrets_manage")]
    SecretsManage,
    #[serde(rename = "secrets_use")]
    SecretsUse,
    #[serde(rename = "heartbeats_ping")]
    HeartbeatsPing,
    #[serde(rename = "telemetry_query_restricted")]
    TelemetryQueryRestricted,
    #[serde(rename = "telemetry_data_source_update")]
    TelemetryDataSourceUpdate,
    /// A value this build of the SDK does not know about.
    ///
    /// The API adds enum values as a backwards-compatible change. This holds
    /// the value verbatim and serializes back to it unchanged, so writing back
    /// a resource you read does not discard it.
    #[serde(untagged)]
    Unknown(String),
}

impl Default for TeamRoleNames {
    fn default() -> TeamRoleNames {
        Self::CatalogEditor
    }
}

// --- generated by scripts/fix_generated.py ---

impl ApiKeysCreatePayloadV1 {
    /// Sets `comments`.
    #[must_use]
    pub fn set_comments(mut self, value: impl Into<String>) -> Self {
        self.comments = Some(value.into());
        self
    }

    /// Sets `expires_at`.
    #[must_use]
    pub fn set_expires_at(mut self, value: chrono::DateTime<chrono::FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn set_name(mut self, value: impl Into<String>) -> Self {
        self.name = value.into();
        self
    }

    /// Sets `role_names`.
    #[must_use]
    pub fn set_role_names(mut self, value: Vec<RoleNames>) -> Self {
        self.role_names = value;
        self
    }

    /// Sets `team_ids`.
    #[must_use]
    pub fn set_team_ids(mut self, value: Vec<String>) -> Self {
        self.team_ids = value;
        self
    }

    /// Sets `team_role_names`.
    #[must_use]
    pub fn set_team_role_names(mut self, value: Vec<TeamRoleNames>) -> Self {
        self.team_role_names = value;
        self
    }
}
