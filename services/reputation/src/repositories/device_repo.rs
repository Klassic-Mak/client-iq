use std::collections::HashMap;

use crate::models::device::{Device, RiskSnapshot};
use crate::database::db_init::{get_collection};
use mongodb::Cursor;
use mongodb::options::{FindOneAndUpdateOptions, FindOptions, ReturnDocument};
use mongodb::{Collection, bson::{DateTime, oid::ObjectId}, error::Error, results::InsertOneResult,bson::{doc,to_bson}};
use thiserror::{Error};

#[derive(Debug)]
pub struct DeviceRepo{
    pub collection: Collection<Device>,
}


#[derive(Debug,Clone)]
pub struct UpdateDevice{
    pub risk_score: i8,
    pub risk_history: Vec<RiskSnapshot>,
    pub device_metadata: HashMap<String,serde_json::Value>,
}






impl DeviceRepo{
    pub async fn new(&self) -> Self{
        let col = get_collection("devices").await.expect("failed to get collection");
        DeviceRepo{
            collection: col,
        }
    }

    pub async fn create(self,mut device: Device) -> Result<InsertOneResult,Error>{
        device.first_seen = DateTime::now();
        device.last_seen =  DateTime::now();

        let result = self.collection.insert_one(&device).await?;
        
        device.id = Some(result.inserted_id.as_object_id().expect("Inserted ID is not an ObjectId"),);
        Ok(result)
    }

    pub async fn find_by_id(self,id: ObjectId) -> Result<Option<Device>,Error>{
        let filter = doc! { "_id": id };

        let device = self.collection.find_one(filter).await?;

        Ok(device)
    }

    pub async fn find_by_visitor_id(self,visitor_id: ObjectId) -> Result<Option<Device>,Error>{
        let filter =  doc!{"visitor_id": visitor_id};

        let device = self.collection.find_one(filter).await?;

        Ok(device)
    }


    
    pub async fn find_all_device(&self,device_id: ObjectId,limit: i64,skip: u64) -> Result<Cursor<Device>,Error>{
        let filter = doc!{"_id": device_id};

        let opt = FindOptions::builder().limit(limit).skip(skip).sort(doc!{"last_seen_at": -1}).build();

        let devices = self.collection.find(filter).await?;

        Ok(devices)


    }

   
    pub async fn update(&self, device_id: ObjectId, update_device: &Device) -> Result<Option<Device>, Error> {
        let filter = doc! { "_id": device_id };

        let update = doc! {
            "$set": {
                "trust_score": update_device.trust_score as i32,
                "risk_history": to_bson(&update_device.risk_history)?,
                "device_meta": to_bson(&update_device.device_metadata)?,
                "last_seen": DateTime::now(),
            },
        };

        // let options = FindOneAndUpdateOptions::builder()
        //     .return_document(ReturnDocument::After)
        //     .build();

        let updated = self
            .collection
            .find_one_and_update(filter, update).await?;


        Ok(updated)
    }

    pub async fn delete(&self,device_id: ObjectId) -> Result<(),Error>{
        let filter = doc! {"_id": device_id};

        let _ = self.collection.find_one_and_delete(filter).await?;

        Ok(())
    }

    
         

    
    // pub async fn devices_collection(client: &Client) -> mongodb::Collection<mongodb::bson::Document> {
    //     client.database("device_intel").collection("devices")
    // }
    
    
    

}
