#!/bin/bash
set -e -o pipefail

cd "$(dirname "${0}")"
source ../common.sh

NO_OP_RUN=true
TMP_FILE=$(mktemp)
for MIN_MEASUREMENT_COUNT in $(seq 1 ${1})
do
    for COMPILER in ${CPP_COMPILERS}
    do
        for TEST in syncless atomic concurrent ramalhete vyukov serial textbook lockfree michael_scott nikolaev_bounded kirsch_1fifo kirsch_bounded_1fifo onetbb onetbb_bounded
        do
            TEST_RUN="${HOST}-${COMPILER}-${TEST}"
            LOG_FILE="measurements/${TEST_RUN}.log"
            if [ -f "${LOG_FILE}" ] && [ $(wc -l < "${LOG_FILE}") -ge ${MIN_MEASUREMENT_COUNT} ]
            then
                continue
            fi
            NO_OP_RUN=false
            
            while true
            do        
                echo -n "C++ ${TEST_RUN} ${MIN_MEASUREMENT_COUNT}: "
                
                resetTimeSpentStats
                
                cd ..
                "./c++/build.$(uname --machine).${COMPILER}/silo" ${TEST} 2>&1 | tee "${TMP_FILE}"
                cd c++
                
                assertNotThrottled
                if assertTimeSpentStats
                then
                    break
                fi
            done
                
            CURRENT_TIME=$(date -Iminutes)
            echo -n "${CURRENT_TIME} " >> "${LOG_FILE}"
            cat "${TMP_FILE}" | tail -n 1 >> "${LOG_FILE}"
        done
    done
done
rm "${TMP_FILE}"

if ${NO_OP_RUN}
then
    exit 1
fi
exit 0
