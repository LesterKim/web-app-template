# Evaluation fixture example

`cargo run -p ai_evals` reads the sample configuration and two synthetic examples. It reports how many examples it loaded. No model runs and the example does not produce a quality score.

A product that adds an AI feature should capture and review its traces before introducing an evaluator. Register an evaluator as a delivery gate only after its failure mode and its agreement with human judgements are documented. See section A11 of the [engineering requirements](../../documentation/engineering-requirements.md).
