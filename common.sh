readCpuDef()
{
    while read HOST CPU_MODEL CPU_FREQ NO_TURBO BOOST WO_SMT JAVA_VERSIONS RUST_BACKENDS CPP_COMPILERS
    do
        if lscpu | grep "Model name:" | grep --quiet ${CPU_MODEL}
        then
            break
        fi
        HOST=""
    done <<< $(cat cpu.def | sed '/#.*$/d' | sed '/^[[:space:]]*$/d')
    if [ -z "${HOST}" ]
    then
        echo "Unknown CPU model."
        exit 1
    fi
    export HOST CPU_FREQ

    JAVA_VERSIONS=$(echo ${JAVA_VERSIONS} | sed 's/_/ /g')
    RUST_BACKENDS=$(echo ${RUST_BACKENDS} | sed 's/_/ /g')
    CPP_COMPILERS=$(echo ${CPP_COMPILERS} | sed 's/_/ /g')
    export JAVA_VERSIONS RUST_BACKENDS CPP_COMPILERS
}

assertNotThrottled()
{
    if sudo vcgencmd get_throttled &> /dev/null
    then
        THROTTLED=$(sudo vcgencmd get_throttled)
        if [ "${THROTTLED}" != "throttled=0x0" ]
        then
            echo "The CPU has been throttled; restart the host and retry."
            touch measurements/throttled.restart
            exit 1
        fi
    fi
}

resetTimeSpentStats()
{
    for POLICY in /sys/devices/system/cpu/cpufreq/policy*
    do
        if [ ! -d ${POLICY}/stats ]
        then
            continue
        fi
        sudo sh -c "echo 1 > ${POLICY}/stats/reset"
    done
}

assertTimeSpentStats()
{
    for POLICY in /sys/devices/system/cpu/cpufreq/policy*
    do
        if [ ! -d ${POLICY}/stats ]
        then
            continue
        fi
        TIME_SPENT_IN_WRONG_STATE=$( \
            cat ${POLICY}/stats/time_in_state | grep -v "^${CPU_FREQ} " | cut -f 2 -d " " | \
            awk '{ sum += $1 } END { print sum + 0 }')
        if [ ${TIME_SPENT_IN_WRONG_STATE} -ne 0 ]
        then
            echo "The CPU has been throttled during the test; retrying."
            touch measurements/throttled.retry
            return 1
        fi
    done
    return 0
}
