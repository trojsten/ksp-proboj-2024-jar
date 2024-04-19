#!/bin/bash

set -ueo pipefail

test_error(){
    cat $log | grep "ERRO"
}

log=$(mktemp)

while true
do
    ./runner config.json games.json 2> $log

    echo "new run"

    test_error && break
done

cat $log

rm $log

echo "done"
