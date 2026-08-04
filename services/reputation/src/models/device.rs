use std::collections::HashMap;

use mongodb::bson::{DateTime, oid};
use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskSnapshot {
    pub timestamp: DateTime,
    pub risk_score: i32,
}


#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct Device{
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<oid::ObjectId>,
    pub visitor_id: oid::ObjectId,
    pub trust_score: i32,
    pub first_seen: DateTime,
    pub last_seen: DateTime,
    pub risk_history: Vec<RiskSnapshot>,
    pub device_metadata: HashMap<String, serde_json::Value>,

}



#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct DeviceRequest{
    pub visitor_id: oid::ObjectId,
    pub trust_score: i8,
    pub first_seen: DateTime,
    pub last_seen: DateTime,
    pub risk_history: Vec<RiskSnapshot>,
    pub device_metadata: HashMap<String, serde_json::Value>,

}

#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct DeviceResponse{
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<oid::ObjectId>,
    pub visitor_id: oid::ObjectId,
    pub trust_score: i8,
    pub first_seen: DateTime,
    pub last_seen: DateTime,
    pub risk_history: Vec<RiskSnapshot>,
    pub device_metadata: HashMap<String, serde_json::Value>,

}