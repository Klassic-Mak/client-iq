use mongodb::bson::{DateTime, oid::ObjectId};
use serde::{Deserialize,Serialize};

#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct FingerPrintHistory{
    #[serde(rename = "_id", skip_serializing_if= "Option::is_none" )]
    pub id: Option<ObjectId>,
    pub visitor_id: ObjectId,
    pub timestamp: DateTime,
    pub risk_score: i8,
    pub event: String,
}


#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct FingerPrintHistoryRequest{
    pub visitor_id: ObjectId,
    pub timestamp: DateTime,
    pub risk_score: i8,
    pub event: String,
}

#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct FingerPrintHistoryResponse{
    #[serde(rename = "_id", skip_serializing_if= "Option::is_none" )]
    pub id: Option<ObjectId>,
    pub visitor_id: ObjectId,
    pub timestamp: DateTime,
    pub risk_score: i8,
    pub event: String,
}