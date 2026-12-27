When polling the device fails, zigbee2mqtt-rs logs `ACW02 polling failed: <error>` as an error in
its log. zigbee2mqtt prints the same text with `console.error`, so it appears only on the
process's standard error, not in zigbee2mqtt's log or the frontend.
