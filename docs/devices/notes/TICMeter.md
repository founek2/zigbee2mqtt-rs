The exposed values follow the meter's TIC mode, electrical mode and contract, and whether it injects
power. zigbee2mqtt works them out only when it publishes the device's exposes (at a start or when an
option changes), so after a change on the meter the list stays as it was until then. Here the
exposes are updated as soon as the TICMeter sends another TIC mode, electrical mode or contract, or
its first injected power.

The `translation` option changes the names and descriptions of the values, as in zigbee2mqtt, but
not the descriptions of the options. zigbee2mqtt also translates those, as a side effect, and puts
each one on the wrong option.

A date the TICMeter sends as a 64-bit integer is shown here. zigbee2mqtt fails to convert such a
message, and publishes none of its values.
