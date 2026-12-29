#!/bin/sh
# run.sh <python> <file.py> ...: with memory kept instead of given back, about a fifth faster
export MALLOC_MMAP_THRESHOLD_=4294967296 MALLOC_TRIM_THRESHOLD_=8589934592 MALLOC_TOP_PAD_=268435456 THP_MEM_ALLOC_ENABLE=1
exec "$@"
