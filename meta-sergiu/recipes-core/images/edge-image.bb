SUMMARY = "Minimal image with edge-heartbeat"
LICENSE = "MIT"

IMAGE_INSTALL = "packagegroup-core-boot edge-heartbeat ${CORE_IMAGE_EXTRA_INSTALL}"
IMAGE_LINGUAS = " "

inherit core-image
