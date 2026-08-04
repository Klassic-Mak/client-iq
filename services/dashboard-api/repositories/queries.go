package repositories

import "go.mongodb.org/mongo-driver/mongo"

func DevicesCollection(client *mongo.Client) *mongo.Collection {
	return client.Database("device_intel").Collection("devices")
}

func FingerprintHistoryCollection(client *mongo.Client) *mongo.Collection {
	return client.Database("device_intel").Collection("fingerprint_history")
}
