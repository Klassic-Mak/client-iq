package db

import "go.mongodb.org/mongo-driver/mongo"

func APIKeysCollection(client *mongo.Client) *mongo.Collection {
	return client.Database("device_intel").Collection("api_keys")
}
