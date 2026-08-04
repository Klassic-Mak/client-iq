use crate::models::fingerprint_history::{self, FingerPrintHistory};
use crate::database::db_init::get_collection;
use mongodb::bson::DateTime;
use mongodb::{Collection,error::Error,results::InsertOneResult};



#[derive(Debug)]
pub struct FingerPrintRepo{
    collection: Collection<FingerPrintHistory>
}

impl FingerPrintRepo{
    pub async fn new(&self) -> Self{
        let col = get_collection("fingerprint_histories").await.expect("faoiled to get collection");
        FingerPrintRepo{
            collection: col
        }
    }

    pub async fn create(&self,mut fingerprint_history: FingerPrintHistory) -> Result<InsertOneResult,Error>{
        fingerprint_history.timestamp = DateTime::now();

        let result = self.collection.insert_one(&fingerprint_history).await?;

        fingerprint_history.id = Some(result.inserted_id.as_object_id().expect("Inserted ID is not an ObjectId"),);

        Ok(result)
    }

    // pub fn fingerprint_history_collection(client: &Client) -> mongodb::Collection<mongodb::bson::Document> {
    //     client.database("device_intel").collection("fingerprint_history")
    // }

    // pub fn fingerprint_history_collection(client: &Client) -> mongodb::Collection<mongodb::bson::Document> {
    //     client.database("device_intel").collection("fingerprint_history")
    // }
}






