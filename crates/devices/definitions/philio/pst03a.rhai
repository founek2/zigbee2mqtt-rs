// Philio PST03A — 4-in-1 sensor (motion, door / window, temperature, illuminance)
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/philio/pst03a.py
// (zha-quirks 2.6.0): motion is the IAS zone of endpoint 1, which never reports its end (ZHA clears
// it after 30 s; here after `occupancy_timeout`, 90 s by default); the door / window contact is the
// IAS zone of endpoint 2; temperature and illuminance come on endpoint 1 although the device doesn't
// list those clusters, so nothing is configured for them. The quirk drops the battery cluster, so
// no battery is exposed.

device(#{
    zigbee_model: ["PST03A-v2.2.5"],
    model: "PST03A",
    vendor: "Philio",
    description: "4-in-1 sensor (motion, door / window, temperature, illuminance)",

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "tamper"], endpoint_id: 1, alarm_timeout: true }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"], endpoint_id: 2 }),
        temperature(#{ reporting: false }),
        illuminance(#{ reporting: false }),
    ],
});
