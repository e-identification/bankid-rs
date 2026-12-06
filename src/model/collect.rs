use derive_builder::Builder;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Pending,
    Complete,
    Failed,
}

/// BankID may add new hint codes without notice. Unrecognized codes deserialize to
/// [`HintCode::Unknown`], for which a general message should be presented to the user.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum HintCode {
    // Pending
    OutstandingTransaction,
    NoClient,
    Started,
    #[serde(rename = "userMrtd")]
    UserMRTD,
    UserCallConfirm,
    UserSign,
    Processing,
    UserStepUp,
    UserFace,
    // Failed
    ExpiredTransaction,
    CertificateErr,
    UserCancel,
    Cancelled,
    StartFailed,
    UserDeclinedCall,
    NotSupportedByUserApp,
    MrtdVerificationFailed,
    FacialRecognitionFailed,
    NfcNotSupportedByDevice,
    MultipleBankIdsOnDevice,
    StepUpFailed,
    /// A hint code not known by this version of the crate.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
#[builder(setter(strip_option))]
pub struct Collect {
    /// The orderRef in question.
    pub order_ref: String,
    /// The status of the order in question.
    ///
    /// # Status
    /// pending - The order is being processed. hintCode describes the status of the order.
    /// failed - Something went wrong with the order. hintCode describes the error.
    /// complete - The order is complete. completionData holds user information.
    pub status: Status,
    /// Describes the status of the order.
    pub hint_code: Option<HintCode>,
    /// Only present for complete orders.
    pub completion_data: Option<CompletionData>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
pub struct CollectPayload {
    /// Used to collect the status of the order.
    pub order_ref: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompletionData {
    /// Information related to the user.
    pub user: User,
    /// Information related to the device.
    pub device: Device,
    /// The date the BankID was issued to the user.
    pub bank_id_issue_date: String,
    /// Information about extra verifications that were part of the transaction.
    pub step_up: Option<StepUp>,
    /// The signature. Base64-encoded
    pub signature: String,
    /// The OCSP response. Base64-encoded
    pub ocsp_response: String,
    /// The risk level of the order. Only returned if requested with `return_risk`, and it may be absent if the
    /// risk could not be calculated.
    pub risk: Option<Risk>,
}

/// Information about extra verifications that were part of the transaction.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct StepUp {
    /// Whether an MRTD check was performed before the order was completed.
    #[serde(default)]
    pub mrtd: bool,
    /// Whether the order was stepped up with facial recognition.
    #[serde(default)]
    pub face: bool,
}

/// The risk level of an order based on the data available in the order.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Risk {
    /// No or low risk identified in the available order data.
    Low,
    /// Might require further action, investigation or follow-up based on the order data.
    Moderate,
    /// The order should be blocked or cancelled and needs further action, investigation or follow-up.
    High,
    /// A risk level not known by this version of the crate.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
pub struct User {
    /// The personal number
    pub personal_number: String,
    /// The given name and surname of the user
    pub name: String,
    /// The given name of the user.
    pub given_name: String,
    /// The surname of the user.
    pub surname: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// The IP address of the user agent as the BankID server discovers it
    pub ip_address: String,
    /// Unique hardware identifier for the user’s device.
    pub uhi: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
pub struct Cert {
    ///  Start of validity of the users BankID
    pub not_before: String,
    /// End of validity of the Users BankID
    pub not_after: String,
}
