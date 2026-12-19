# FoodScope Lab runtime image. The binary (target/x86_64-unknown-linux-musl/release/foodscope, built by
# server/scripts/deploy.sh) is copied next to this file. Templates, static files and the product data are
# embedded in it: the server reads no files at runtime and makes no outbound connections, so no CA bundle is
# needed. alpine provides busybox wget for the compose healthcheck.
FROM alpine:3.20
RUN addgroup -S -g 10001 foodscope \
 && adduser -S -D -H -u 10001 -G foodscope -s /sbin/nologin foodscope
COPY foodscope /usr/local/bin/foodscope
# PRODUCTION=1 enables the placeholder-host gate for SITE_URL and CONTACT_URL (src/config.rs). The gate is
# evaluated on first render, not at startup, so deploy/scripts check a rendered page as well as /healthz.
ENV PORT=8810 \
    PRODUCTION=1
EXPOSE 8810
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/foodscope"]
