Ported from ZHA's quirk `zhaquirks/philio/pst03a.py` (zha-quirks 2.6.0); zigbee2mqtt doesn't have
this device. Left out: the battery, which the quirk removes, so whether the device reports it
usefully isn't known. Temperature and illuminance arrive on endpoint 1 although the device doesn't
list those clusters, so no reporting is configured for them. Motion has no "clear" message: it is
cleared after `occupancy_timeout` (90 s by default; ZHA uses 30 s). Not tested on hardware.
