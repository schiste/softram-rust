# SoftRAM-rs container: the static Linux binary from the GitHub release, and
# nothing else. The build context is assembled by .github/workflows/packages.yml:
#   amd64/softram, arm64/softram, LICENSE, README.md
#
#   docker run -it --rm ghcr.io/schiste/softram-rust
#
# Doubles your container's RAM. Your host's RAM is someone else's problem.
FROM scratch
ARG TARGETARCH
COPY ${TARGETARCH}/softram /softram
COPY LICENSE README.md /
# crossterm writes ANSI directly; these just tell it colour is welcome.
ENV TERM=xterm-256color COLORTERM=truecolor
ENTRYPOINT ["/softram"]
