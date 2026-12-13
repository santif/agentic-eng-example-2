Feature: Share a workshop between the web and a participant agent

  Scenario: A cancellation promotes the first waiting participant
    Given Clara can organize workshops and Ana and Bruno can enroll
    When Clara enters a capacity of zero
    Then the capacity field retains the input and reports an error
    When Clara sets the capacity to one, saves the draft and publishes it
    And Bruno searches the schedule through his agent
    Then the workshop has one free seat
    When Ana enrolls on the web
    Then Ana sees her confirmation
    When Bruno confirms a request to take a free seat only
    Then the agent receives workshop_full
    When Bruno accepts a waitlist place with a new intent
    Then the agent receives waiting
    When Ana confirms cancellation on the web
    And Bruno opens his enrollments in the browser
    Then Bruno sees his confirmed seat

  Scenario: A participant declines the waitlist
    Given the participant approved an attempt to take a free seat only
    When the agent submits the request to a full workshop
    Then the agent receives workshop_full
    When the agent shows the workshop, time and effect of joining the queue
    And the participant declines
    Then there is no second enrollment request
