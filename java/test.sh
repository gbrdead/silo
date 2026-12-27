#!/bin/bash
set -e -o pipefail

cd "$(dirname "${0}")"
source ../common.sh

NO_OP_RUN=true
TMP_FILE=$(mktemp)
for MIN_MEASUREMENT_COUNT in $(seq 1 ${1})
do
    for JAVA_VER in ${JAVA_VERSIONS}
    do
        for TEST in syncless concurrent transfer jctools serial textbook blocking_array blocking_linked
        do
            TEST_RUN="${HOST}-${JAVA_VER}-${TEST}"
            LOG_FILE="measurements/${TEST_RUN}.log"
            if [ -f "${LOG_FILE}" ] && [ $(wc -l < "${LOG_FILE}") -ge ${MIN_MEASUREMENT_COUNT} ]
            then
                continue
            fi
            NO_OP_RUN=false
            
            while true
            do        
                echo -n "Java ${TEST_RUN} ${MIN_MEASUREMENT_COUNT}: "
                
                resetTimeSpentStats
                    
                cd ..
                /usr/lib/jvm/java-${JAVA_VER}-openjdk-*/bin/java -jar ./java/target/silo-*.jar ${TEST} 2>&1 | tee "${TMP_FILE}"
                cd java
            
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
