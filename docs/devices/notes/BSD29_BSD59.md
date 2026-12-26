The plug keeps asking for the time, and its `genTime` reads are never answered. zigbee2mqtt
stops answering them only from its next start on, so it still answers a plug that joined while
it ran until it restarts.
