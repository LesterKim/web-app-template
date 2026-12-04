@context:greetings
Feature: A visitor can read the greetings
  Sources: greeting-list (Decision), use-case-telemetry (A9).

  @source:greeting-list @source:use-case-telemetry
  Scenario: A visitor reads an available greeting
    Given greeting 17 says "Welcome, visitor"
    When the visitor requests the greetings
    Then the visitor receives greeting 17 saying "Welcome, visitor"

  @source:greeting-list @source:use-case-telemetry
  Scenario: There are no greetings to read
    Given there are no greetings
    When the visitor requests the greetings
    Then the visitor receives an empty list

  @source:greeting-list @source:use-case-telemetry
  Scenario: The greetings are unavailable
    Given the greetings cannot be retrieved
    When the visitor requests the greetings
    Then the visitor learns the greetings are unavailable
