#!/bin/bash
set -e -o pipefail

LANGUAGES="java rust c++"

cd "$(dirname "${0}")"
source ./common.sh


############################## CPU start ##############################

assertNotThrottled
readCpuDef

sudo sh -c "echo on > /sys/devices/system/cpu/smt/control"
if [ $(lscpu | grep "Thread(s) per core:" | sed 's/^[^:]*: *//') -gt 1 ]
then
    SMT=true
else
    SMT=false
fi

sudo cpupower --cpu all frequency-set --governor performance --min "${CPU_FREQ}" --max "${CPU_FREQ}"

if [ ${NO_TURBO} != "N/A" ]
then
    sudo sh -c "echo ${NO_TURBO} > /sys/devices/system/cpu/intel_pstate/no_turbo"
fi

if [ ${BOOST} != "N/A" ]
then
    sudo sh -c "echo ${BOOST} > /sys/devices/system/cpu/cpufreq/boost"
fi

sudo sh -c "echo 0 > /proc/sys/kernel/randomize_va_space"

############################## CPU end ##############################


for LANGUAGE in ${LANGUAGES}
do
    mkdir -p "${LANGUAGE}/measurements"
done

#for COMPILER in gcc clang
#do
#    (cd c++ && make -C "build.$(uname --machine).${COMPILER}")
#done
#(cd rust && cargo build --profile release_default --target-dir "target.$(uname --machine)")
#if [ -d ../rustc_codegen_gcc ]
#then
#	(cd rust && CHANNEL=release ../../rustc_codegen_gcc/y.sh cargo build --profile release_gcc --target-dir "target.$(uname --machine)")
#fi
#(cd java && mvn package)

run()
{
    if "./${LANGUAGE}/test.sh" ${MIN_MEASUREMENT_COUNT}
    then
        return 0
    fi
    return 1
}

for MIN_MEASUREMENT_COUNT in $(seq 1 1000000)
do
    while true
    do
        NO_OP_RUN=true
        
        for LANGUAGE in ${LANGUAGES}
        do
            if ${SMT}
            then
                sudo sh -c "echo on > /sys/devices/system/cpu/smt/control"
                HOST="${HOST}_smt" run && NO_OP_RUN=false
                if [ ${WO_SMT} = "yes" ]
                then
                    sudo sh -c "echo off > /sys/devices/system/cpu/smt/control"
                    HOST="${HOST}" run && NO_OP_RUN=false
                fi
            else
                HOST="${HOST}" run && NO_OP_RUN=false
            fi
        done
        readCpuDef
        
        if ${NO_OP_RUN}
        then
            break
        fi
    done
done
