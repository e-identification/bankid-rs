use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::model::PhoneRequirement;

use super::UserVisibleDataFormat;

/// Indicates whether the user or the RP initiated the phone call.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum CallInitiator {
    /// The user called the RP.
    #[serde(rename = "user")]
    User,
    /// The RP called the user.
    #[serde(rename = "RP")]
    RP,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PhoneAuthenticate {
    /// Used to collect the status of the order
    pub order_ref: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
#[builder(setter(strip_option))]
pub struct PhoneAuthenticatePayload {
    /// The personal number of the user. 12 digits.
    pub personal_number: String,
    /// Indicate if the user or the RP initiated the phone call.
    pub call_initiator: CallInitiator,
    /// Requirements on how the order must be performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub requirement: Option<PhoneRequirement>,
    /// Text displayed to the user during authentication with BankID.
    /// The text must be encoded as UTF-8 and then base 64 encoded.
    /// 1—1 500 characters after base 64 encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub user_visible_data: Option<String>,
    /// Data not displayed to the user. String. The value must be base 64-encoded.
    /// 1-1 500 characters after base 64-encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub user_non_visible_data: Option<String>,
    /// The format of `user_visible_data`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub user_visible_data_format: Option<UserVisibleDataFormat>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PhoneSign {
    /// Used to collect the status of the order
    pub order_ref: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Builder)]
#[serde(rename_all = "camelCase")]
#[builder(setter(strip_option))]
pub struct PhoneSignPayload {
    /// The personal number of the user. 12 digits.
    pub personal_number: String,
    /// Indicate if the user or the RP initiated the phone call.
    pub call_initiator: CallInitiator,
    /// Requirements on how the order must be performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub requirement: Option<PhoneRequirement>,
    /// The text to be displayed and signed. The text must be encoded as UTF-8 and then base 64
    /// encoded. 1-40 000 characters after base 64 encoding.
    pub user_visible_data: String,
    /// Data not displayed to the user. String. The value must be base 64-encoded.
    /// 1-200 000 characters after base 64-encoding.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub user_non_visible_data: Option<String>,
    /// The format of `user_visible_data`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default = "Option::None")]
    pub user_visible_data_format: Option<UserVisibleDataFormat>,
}
