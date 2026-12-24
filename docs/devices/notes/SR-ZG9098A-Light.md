When the module is switched between light and curtain mode, the configure sees the new model
and interviews the device again, as zigbee2mqtt does. zigbee2mqtt-rs uses the new mode's
definition as soon as that interview ends; zigbee2mqtt does so at the device's next message.
