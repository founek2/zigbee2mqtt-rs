The exposed values follow the meter's TIC mode and tariff. zigbee2mqtt works them out only when it
publishes the device's exposes (at a start or when an option changes), so after the meter changes
mode or tariff the list stays as it was until then. Here the exposes are updated as soon as the
meter sends another `linkyMode` or `currentTarif` (and once after each start, with the first of them).
