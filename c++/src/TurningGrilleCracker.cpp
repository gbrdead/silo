#include "TurningGrilleCracker.hpp"

#include <stdexcept>
#include <cmath>
#include <iostream>
#include <iomanip>
#include <algorithm>
#include <optional>
#include <sstream>
#include <boost/algorithm/string.hpp>
#include <boost/algorithm/string/regex.hpp>
#include <boost/algorithm/string/predicate.hpp>


namespace voidland::concurrent
{

bool VERBOSE = (std::getenv("VERBOSE") != nullptr) && boost::iequals("true", std::getenv("VERBOSE"));

}

namespace voidland::concurrent::turning_grille
{


boost::regex NOT_CAPITAL_ENGLISH_LETTERS_RE("[^A-Z]");


TurningGrilleCrackerImplDetails::~TurningGrilleCrackerImplDetails()
{
}

std::string TurningGrilleCrackerImplDetails::milestonesSummary(TurningGrilleCracker& cracker)
{
    return "";
}


TurningGrilleCracker::TurningGrilleCracker(const std::string& cipherText, unsigned minDetectedWordCount, std::unique_ptr<TurningGrilleCrackerImplDetails> implDetails) :
    grilleCountSoFar(0),
    cipherText(cipherText),
    minDetectedWordCount(minDetectedWordCount),
    wordsTrie(TurningGrilleCracker::WORDS_FILE_PATH),
    candidatesMutex(),
    candidates(),
    grilleCountAtMilestoneStart(0),
    bestGrillesPerSecond(0),
    implDetails(std::move(implDetails))
{
    boost::to_upper(this->cipherText);
    if (boost::regex_match(this->cipherText, NOT_CAPITAL_ENGLISH_LETTERS_RE))
    {
        throw std::invalid_argument("The ciphertext must contain only English letters.");
    }

    this->sideLength = (unsigned)std::sqrt((float)this->cipherText.length());
    if (this->sideLength == 0  ||  this->sideLength % 2 != 0  ||  this->sideLength * this->sideLength != this->cipherText.length())
    {
        throw std::invalid_argument("The ciphertext length must be a square of a positive odd number.");
    }

    this->grilleCount = 1;
    for (unsigned i = 0; i < (this->sideLength * this->sideLength) / 4; i++)
    {
        this->grilleCount *= 4;
    }
}

TurningGrilleCracker::~TurningGrilleCracker()
{
}

std::set<std::string> TurningGrilleCracker::bruteForce()
{
    this->start = std::chrono::steady_clock::now();
    this->milestoneStart = this->start;

    this->implDetails->bruteForce(*this);

    std::chrono::steady_clock::time_point end = std::chrono::steady_clock::now();
    std::chrono::duration<int64_t, std::nano>::rep elapsedTimeNs = std::chrono::duration_cast<std::chrono::nanoseconds>(end - this->start).count();
    uint64_t grillsPerSecond = this->grilleCount * std::nano::den / elapsedTimeNs;

    std::cerr << "Average speed: " << grillsPerSecond << " grilles/s; best speed: " << this->bestGrillesPerSecond << " grilles/s";
    std::string summary = this->implDetails->milestonesSummary(*this);
    if (summary.length() > 0)
    {
        std::cerr << "; " << summary;
    }
    std::cerr << std::endl;

    if (this->grilleCountSoFar.load(std::memory_order_acquire) != this->grilleCount)
    {
        throw std::runtime_error("Some grilles got lost.");
    }

    return std::move(this->candidates);
}

uint64_t TurningGrilleCracker::applyGrille(const Grille& grille)
{
    std::string candidateBuf;
    candidateBuf.reserve(this->cipherText.length());

    for (unsigned rotation = 0; rotation < 4; rotation++)
    {
        for (unsigned y = 0; y < this->sideLength; y++)
        {
            for (unsigned x = 0; x < this->sideLength; x++)
            {
               if (grille.isHole(x, y, rotation))
               {
                   candidateBuf += this->cipherText[y * this->sideLength + x];
               }
            }
        }
    }

    this->findWordsAndReport(candidateBuf);
    std::reverse(candidateBuf.begin(), candidateBuf.end());
    this->findWordsAndReport(candidateBuf);

    return this->grilleCountSoFar.fetch_add(1, std::memory_order_release) + 1;
}

void TurningGrilleCracker::registerOneAppliedGrill(uint64_t grilleCountSoFar)
{
    if (grilleCountSoFar % (this->grilleCount / 1000) == 0)   // A milestone every 0.1%.
    {
        std::chrono::steady_clock::time_point milestoneEnd = std::chrono::steady_clock::now();
        this->implDetails->tryMilestone(*this, milestoneEnd, grilleCountSoFar);
    }
}

std::optional<uint64_t> TurningGrilleCracker::milestone(const std::chrono::steady_clock::time_point& milestoneEnd, uint64_t grilleCountSoFar, const std::string& milestoneDetailsStatus)
{
    std::chrono::steady_clock::duration elapsedTime = milestoneEnd - this->milestoneStart;
    std::chrono::duration<int64_t, std::nano>::rep elapsedTimeNs = std::chrono::duration_cast<std::chrono::nanoseconds>(elapsedTime).count();
    if (elapsedTimeNs > 0  &&  grilleCountSoFar >= this->grilleCountAtMilestoneStart)
    {
        uint64_t grilleCountForMilestone = grilleCountSoFar - this->grilleCountAtMilestoneStart;
        uint64_t grillesPerSecond = grilleCountForMilestone * std::nano::den / elapsedTimeNs;
        if (grillesPerSecond > this->bestGrillesPerSecond)
        {
            this->bestGrillesPerSecond = grillesPerSecond;
        }

        if (VERBOSE)
        {
            float done = grilleCountSoFar * 100.0 / this->grilleCount;

            std::cerr << std::fixed << std::setprecision(1) << done << "% done; ";
            std::cerr << "current speed: " << grillesPerSecond << " grilles/s; ";
            std::cerr << "best speed so far: " << this->bestGrillesPerSecond << " grilles/s";
            if (milestoneDetailsStatus.length() > 0)
            {
                std::cerr << "; " << milestoneDetailsStatus;
            }
            std::cerr << std::endl;
        }

        this->milestoneStart = milestoneEnd;
        this->grilleCountAtMilestoneStart = grilleCountSoFar;

        return std::optional<uint64_t>(grillesPerSecond);
    }
    return std::optional<uint64_t>();
}

void TurningGrilleCracker::findWordsAndReport(const std::string& candidate)
{
    unsigned wordsFound = this->wordsTrie.countWords(candidate);
    if (wordsFound >= this->minDetectedWordCount)
    {
        {
            std::lock_guard candidatesLock(this->candidatesMutex);
            this->candidates.insert(candidate);
        }
        if (VERBOSE)
        {
            std::cout << (std::to_string(wordsFound) + ": " + candidate + '\n');
        }
    }
}


TurningGrilleCrackerProducerConsumer::TurningGrilleCrackerProducerConsumer(unsigned initialConsumerCount, unsigned producerCount, std::unique_ptr<queue::MpmcPortionQueue<Grille>> portionQueue) :
    initialConsumerCount(initialConsumerCount),
    producerCount(producerCount),
    portionQueue(std::move(portionQueue)),
    consumerCount(0),
    consumerThreads(),
    shutdownNConsumers(0),
    milestoneStateMutex(),
    improving(0),
    addingThreads(true),
    prevGrillesPerSecond(0),
    bestConsumerCount(0),
    bestGrillesPerSecond(0)
{
}

void TurningGrilleCrackerProducerConsumer::bruteForce(TurningGrilleCracker& cracker)
{
    std::vector<std::thread> producerThreads = this->startProducerThreads(cracker);
    this->startInitialConsumerThreads(cracker);

    for (std::thread& producerThread : producerThreads)
    {
        producerThread.join();
    }

    this->portionQueue->stopConsumers();

    std::thread consumerThread;
    while (this->consumerThreads.try_dequeue(consumerThread))
    {
        consumerThread.join();
    }
}

void TurningGrilleCrackerProducerConsumer::tryMilestone(TurningGrilleCracker& cracker, const std::chrono::steady_clock::time_point& milestoneEnd, uint64_t grilleCountSoFar)
{
    if (this->milestoneStateMutex.try_lock())
    {
        std::lock_guard milestoneStateLock(this->milestoneStateMutex, std::adopt_lock);

        std::size_t queueSize = this->portionQueue->getSize();

        std::string milestoneStatus;
        if (VERBOSE)
        {
            std::ostringstream s;
            s << "consumers: " << this->consumerCount.load(std::memory_order_relaxed);
            s << "; queue size: " << queueSize << "/" << this->portionQueue->getMaxSize();
            milestoneStatus = s.str();
        }

        std::optional<uint64_t> grillesPerSecondOpt = cracker.milestone(milestoneEnd, grilleCountSoFar, milestoneStatus);
        if (!grillesPerSecondOpt.has_value())
        {
            return;
        }
        uint64_t grillesPerSecond = *grillesPerSecondOpt;

        if (grillesPerSecond > this->bestGrillesPerSecond)
        {
            this->bestGrillesPerSecond = grillesPerSecond;
            this->bestConsumerCount = this->consumerCount.load(std::memory_order_relaxed);
        }

        if (grilleCountSoFar < cracker.grilleCount)
        {
            if (grillesPerSecond < this->prevGrillesPerSecond)
            {
                this->improving--;
            }
            else if (grillesPerSecond > this->prevGrillesPerSecond)
            {
                this->improving++;
            }

            if (this->improving >= 1 || this->improving <= -2)
            {
                if (this->improving < 0)
                {
                    this->addingThreads = !this->addingThreads;
                }
                this->improving = 0;

                if (this->addingThreads)
                {
                    this->consumerThreads.enqueue(this->startConsumerThread(cracker));
                }
                else
                {
                    this->shutdownNConsumers.fetch_add(1, std::memory_order_release);
                }
            }

            this->prevGrillesPerSecond = grillesPerSecond;
        }
    }
}

std::string TurningGrilleCrackerProducerConsumer::milestonesSummary(TurningGrilleCracker& cracker)
{
    std::ostringstream s;
    s << "best consumer count: " << this->bestConsumerCount;
    return s.str();
}

std::vector<std::thread> TurningGrilleCrackerProducerConsumer::startProducerThreads(TurningGrilleCracker& cracker)
{
    std::vector<std::thread> producerThreads;
    producerThreads.reserve(this->producerCount);

    uint64_t nextIntervalBegin = 0;
    uint64_t intervalLength = std::ceill((double)cracker.grilleCount / this->producerCount);
    for (unsigned i = 0; i < this->producerCount; i++)
    {
        std::unique_ptr<GrilleInterval> grilleInterval = std::make_unique<GrilleInterval>(cracker.sideLength / 2, nextIntervalBegin,
            (i < this->producerCount - 1) ? (nextIntervalBegin + intervalLength) : cracker.grilleCount);

        producerThreads.push_back(std::thread
            {
                [this, grilleInterval = std::move(grilleInterval)]
                {
                    while (true)
                    {
                        std::optional<Grille> grille = grilleInterval->cloneNext();
                        if (!grille)
                        {
                            break;
                        }
                        this->portionQueue->addPortion(std::move(*grille));
                    }
                }
            });

        nextIntervalBegin += intervalLength;
    }

    return producerThreads;
}

void TurningGrilleCrackerProducerConsumer::startInitialConsumerThreads(TurningGrilleCracker& cracker)
{
    for (unsigned i = 0; i < this->initialConsumerCount; i++)
    {
        this->consumerThreads.enqueue(this->startConsumerThread(cracker));
    }
}

std::thread TurningGrilleCrackerProducerConsumer::startConsumerThread(TurningGrilleCracker& cracker)
{
    this->consumerCount.fetch_add(1, std::memory_order_release);

    return std::thread
        {
            [this, &cracker]
            {
                while (true)
                {
                    std::optional<Grille> grille = this->portionQueue->retrievePortion();
                    if (!grille.has_value())
                    {
                        this->consumerCount.fetch_sub(1, std::memory_order_release);
                        break;
                    }
                    uint64_t grilleCountSoFar = cracker.applyGrille(*grille);
                    cracker.registerOneAppliedGrill(grilleCountSoFar);

                    if (this->shutdownNConsumers.load(std::memory_order_relaxed) > 0)
                    {
                        if (this->shutdownNConsumers.fetch_sub(1, std::memory_order_acq_rel) > 0)
                        {
                            if (this->consumerCount.fetch_sub(1, std::memory_order_acq_rel) > 1)        // There should be at least one consumer running.
                            {
                                break;
                            }
                            else
                            {
                                this->consumerCount.fetch_add(1, std::memory_order_release);
                            }
                        }
                        else
                        {
                            this->shutdownNConsumers.fetch_add(1, std::memory_order_relaxed);
                        }
                    }
                }
            }
        };
}


TurningGrilleCrackerSyncless::TurningGrilleCrackerSyncless() :
    workerCount(0),
    milestoneStateMutex(),
    grilleIntervalsCompletion()
{
}

void TurningGrilleCrackerSyncless::bruteForce(TurningGrilleCracker& cracker)
{
    unsigned cpuCount = std::thread::hardware_concurrency();

    std::vector<std::thread> workerThreads = this->startWorkerThreads(cracker, cpuCount);

    for (std::thread& workerThread : workerThreads)
    {
        workerThread.join();
    }
}

void TurningGrilleCrackerSyncless::tryMilestone(TurningGrilleCracker& cracker, const std::chrono::steady_clock::time_point& milestoneEnd, uint64_t grilleCountSoFar)
{
    if (this->milestoneStateMutex.try_lock())
    {
        std::lock_guard milestoneStateLock(this->milestoneStateMutex, std::adopt_lock);

        std::string milestoneStatus;
        if (VERBOSE)
        {
            std::ostringstream s;
            s << "workers: " << this->workerCount.load(std::memory_order_relaxed) << "; completion per worker: ";

            bool first = true;
            for (const std::pair<std::unique_ptr<std::atomic<uint64_t>>, uint64_t>& intervalCompletion : this->grilleIntervalsCompletion)
            {
                if (!first)
                {
                    s << "/";
                }
                else
                {
                    first = false;
                }

                float completion = intervalCompletion.first->load(std::memory_order_relaxed) * 100.0f / intervalCompletion.second;
                s << std::fixed << std::setprecision(1) << completion;
            }
            s << "% done";

            milestoneStatus = s.str();
        }

        cracker.milestone(milestoneEnd, grilleCountSoFar, milestoneStatus);
    }
}

std::vector<std::thread> TurningGrilleCrackerSyncless::startWorkerThreads(TurningGrilleCracker& cracker, unsigned initialWorkerCount)
{
    std::vector<std::thread> workerThreads;
    workerThreads.reserve(initialWorkerCount);

    this->grilleIntervalsCompletion.reserve(initialWorkerCount);

    uint64_t nextIntervalBegin = 0;
    uint64_t intervalLength = std::ceill((double)cracker.grilleCount / initialWorkerCount);
    for (unsigned i = 0; i < initialWorkerCount; i++)
    {
        this->workerCount.fetch_add(1, std::memory_order_relaxed);

        uint64_t nextIntervalEnd = (i < initialWorkerCount - 1) ? (nextIntervalBegin + intervalLength) : cracker.grilleCount;
        std::unique_ptr<GrilleInterval> grilleInterval = std::make_unique<GrilleInterval>(cracker.sideLength / 2, nextIntervalBegin, nextIntervalEnd);

        this->grilleIntervalsCompletion.emplace_back(std::make_pair<std::unique_ptr<std::atomic<uint64_t>>, uint64_t>(
                std::make_unique<std::atomic<uint64_t>>(0),
                (nextIntervalEnd - nextIntervalBegin)));
        std::atomic<uint64_t> *processedGrillsCount = this->grilleIntervalsCompletion.back().first.get();

        workerThreads.push_back(std::thread
            {
                [this, &cracker, grilleInterval = std::move(grilleInterval), processedGrillsCount]
                {
                    while (true)
                    {
                        const Grille* grille = grilleInterval->getNext();
                        if (grille == nullptr)
                        {
                            break;
                        }
                        uint64_t grilleCountSoFar = cracker.applyGrille(*grille);
                        cracker.registerOneAppliedGrill(grilleCountSoFar);

                        processedGrillsCount->fetch_add(1, std::memory_order_relaxed);
                    }
                    this->workerCount.fetch_sub(1, std::memory_order_relaxed);
                }
            });

        nextIntervalBegin += intervalLength;
    }

    return workerThreads;
}


TurningGrilleCrackerSerial::TurningGrilleCrackerSerial()
{
}

void TurningGrilleCrackerSerial::bruteForce(TurningGrilleCracker& cracker)
{
    GrilleInterval grilleInterval(cracker.sideLength / 2, 0, cracker.grilleCount);
    std::chrono::steady_clock::time_point milestoneStart = std::chrono::steady_clock::now();
    uint64_t grilleCountAtMilestoneStart = 0;

    while (true)
    {
        const Grille* grille = grilleInterval.getNext();
        if (grille == nullptr)
        {
            break;
        }
        uint64_t grilleCountSoFar = cracker.applyGrille(*grille);

        if (grilleCountSoFar % (cracker.grilleCount / 1000) == 0)   // A milestone every 0.1%.
        {
            std::chrono::steady_clock::time_point milestoneEnd = std::chrono::steady_clock::now();
            std::chrono::steady_clock::duration elapsedTime = milestoneEnd - milestoneStart;
            std::chrono::duration<int64_t, std::nano>::rep elapsedTimeNs = std::chrono::duration_cast<std::chrono::nanoseconds>(elapsedTime).count();
            if (elapsedTimeNs > 0)
            {
                uint64_t grilleCountForMilestone = grilleCountSoFar - grilleCountAtMilestoneStart;
                uint64_t grillesPerSecond = grilleCountForMilestone * std::nano::den / elapsedTimeNs;
                if (grillesPerSecond > cracker.bestGrillesPerSecond)
                {
                    cracker.bestGrillesPerSecond = grillesPerSecond;
                }

                if (VERBOSE)
                {
                    float done = grilleCountSoFar * 100.0 / cracker.grilleCount;

                    std::cerr << std::fixed << std::setprecision(1) << done << "% done; ";
                    std::cerr << "current speed: " << grillesPerSecond << " grilles/s; ";
                    std::cerr << "best speed so far: " << cracker.bestGrillesPerSecond << " grilles/s";
                    std::cerr << std::endl;
                }

                milestoneStart = milestoneEnd;
                grilleCountAtMilestoneStart = grilleCountSoFar;
            }
        }
    }
}

void TurningGrilleCrackerSerial::tryMilestone(TurningGrilleCracker& cracker, const std::chrono::steady_clock::time_point& milestoneEnd, uint64_t grilleCountSoFar)
{
    cracker.milestone(milestoneEnd, grilleCountSoFar, "");
}


}
