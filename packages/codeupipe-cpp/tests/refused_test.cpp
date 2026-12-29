// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// What the contract refuses when a step is added does not compile.
#include "check.hpp"
#include "steps_test.hpp"

using codeupipe::Payload;
using codeupipe::Pipeline;

struct Order {
    Order copy() const { return *this; }
};
struct OrderFilter : codeupipe::FilterOf<Order> {
    void call(Order&) const override {}
};

template <class T>
concept AFilter = requires(Pipeline& p, T step) { p.add_filter(std::move(step)); };
template <class T>
concept ATap = requires(Pipeline& p, T step) { p.add_tap(std::move(step)); };
template <class Q, class F>
concept AValve = requires(Pipeline& p, Q q, F f) { p.add_valve(std::move(q), std::move(f)); };
template <class T>
concept Writes = requires(T& payload) { payload.insert("a", 1); };
template <class T>
concept APayloadRun = requires(const Pipeline& p, T data) { p.run(data); };

using Lambda = decltype([](Payload&) {});
using Function = void (*)(Payload&);

static_assert(AFilter<SetFilter> && !AFilter<Lambda> && !AFilter<Function> && !AFilter<FailTap>);
static_assert(!AFilter<FlagPredicate> && !AFilter<Pipeline>, "a Pipeline is added with add_pipeline");
static_assert(!AFilter<OrderFilter>, "a step for another type");
static_assert(ATap<FailTap> && !ATap<Lambda> && !ATap<SetFilter>);
static_assert(AValve<FlagPredicate, SetFilter> && !AValve<SetFilter, FlagPredicate> &&
              !AValve<Lambda, SetFilter>);
static_assert(Writes<Payload> && !Writes<const Payload>, "a Tap, a Predicate and a Hook get a const Payload");
static_assert(APayloadRun<Payload> && !APayloadRun<Order>);

TEST(each_shape_is_refused_by_the_compiler) {}

int main() { return check::run(); }
