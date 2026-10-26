#!/bin/sh
input=$(cat)
printf '%s\n' "$input" >> "${COGNIX_PROJECT_DIR:-.}/.hook-audit.log"
