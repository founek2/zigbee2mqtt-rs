// Legrand ZLGP14/ZLGP15/ZLGP16 — Wireless and batteryless scenario switch (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts).
import "green_power";

device(#{
    fingerprint: [#{ model_id: "GreenPower_254", ieee_addr: "^0x00000000005.....$" }],
    model: "ZLGP14/ZLGP15/ZLGP16",
    vendor: "Legrand",
    description: "Wireless and batteryless scenario switch (home arrival/departure, 1-4 switches, daytime day/night)",
    ota: false,
    from_zigbee: [green_power::converter()],
    exposes: [
        e::action(["home_arrival", "home_departure", "press_1", "press_2", "press_3", "press_4",
                   "daytime_day", "daytime_night"]),
    ],
});
