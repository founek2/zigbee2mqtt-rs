herdsman keeps the three weather alert bitmaps in the device's state, under `haloWeather`, so
zigbee2mqtt publishes them with the state from the first weather report on. zigbee2mqtt-rs does
the same, except that it also keeps them when that report is the first message of a device without
any state yet, which zigbee2mqtt drops.
