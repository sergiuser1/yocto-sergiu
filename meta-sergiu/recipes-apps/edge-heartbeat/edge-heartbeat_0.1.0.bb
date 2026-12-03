SUMMARY = "Logs uptime/load/mem/temp as JSON every 10s"
LICENSE = "MIT"
LIC_FILES_CHKSUM = "file://${COMMON_LICENSE_DIR}/MIT;md5=0835ade698e0bcf8506ecda2f7b4f302"

SRC_URI = " \
    file://edge-heartbeat \
    file://edge-heartbeat.service \
"
S = "${WORKDIR}/edge-heartbeat"

# no deps, so no crate:// entries needed
inherit cargo systemd

SYSTEMD_SERVICE:${PN} = "edge-heartbeat.service"

do_install:append() {
    install -d ${D}${systemd_system_unitdir}
    install -m 0644 ${WORKDIR}/edge-heartbeat.service ${D}${systemd_system_unitdir}/
}
