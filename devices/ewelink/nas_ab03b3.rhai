// eWeLink NAS-AB03B3 — Indoor sound and light alarm
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "NAS-AB03B3").

import "local";

device(#{
    zigbee_model: ["NAS-AB03B3"],
    model: "NAS-AB03B3",
    vendor: "eWeLink",
    description: "Indoor sound and light alarm",
    ota: true,

    extend: [
        custom_cluster("customEwelinkSiren", 64529, #{ "alarmSoundMode": #{ id: 8225, type: 32 }, "alarmSoundLevel": #{ id: 8226, type: 32 }, "alarmSoundTime": #{ id: 8227, type: 35 } }),
        local::siren_alarm(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["battery_low"] }),
        battery(#{ percentage: true, percentage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 7200, change: 2 } }),
        numeric(#{ name: "alarm_duration", cluster: "customEwelinkSiren", attribute: "alarmSoundTime", entity_category: "config", description: "Duration in seconds of the alarm", value_min: 1, value_max: 1800, unit: "s" }),
        numeric(#{ name: "volume", cluster: "customEwelinkSiren", attribute: "alarmSoundLevel", entity_category: "config", description: "Indoor siren volume level", value_min: 0, value_max: 15, access: "ALL" }),
        enum_lookup(#{ name: "melody", lookup: [["1", 0], ["2", 1], ["3", 2], ["4", 3], ["5", 4], ["6", 5], ["7", 6], ["8", 7], ["9", 8], ["10", 9], ["11", 10]], cluster: "customEwelinkSiren", attribute: "alarmSoundMode", entity_category: "config", description: "Alarm melody" }),
    ],
});
