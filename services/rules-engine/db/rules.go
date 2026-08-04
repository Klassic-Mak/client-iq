package db

import "go.mongodb.org/mongo-driver/mongo"

func RulesCollection(client *mongo.Client) *mongo.Collection {
	return client.Database("device_intel").Collection("rules")
}

func BlocklistsCollection(client *mongo.Client) *mongo.Collection {
	return client.Database("device_intel").Collection("blocklists")
}
