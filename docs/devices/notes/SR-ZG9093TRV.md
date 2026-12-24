The configure sends its reportings and reads one after another, where zigbee2mqtt sends each
group of them at once (`Promise.all`); what the device receives is the same. A failed time sync
at the end of the configure isn't logged.

When a setpoint report comes before the device's away mode is known, zigbee2mqtt waits for the
read of `awayOrBoostMode` before it publishes the report. zigbee2mqtt-rs publishes the report's
other values right away and `current_heating_setpoint` when the read is answered.
