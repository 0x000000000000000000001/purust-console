module Test.Main where

import Prelude

import Effect (Effect)
import Effect.Class.Console as Console
import Test.Checks as Checks

main :: Effect Unit
main = if Checks.scenario == 0 then baseline else Checks.run

baseline :: Effect Unit
baseline = do
  Console.log "log"
  Console.warn "warn"
  Console.error "error"
  Console.info "info"
  Console.debug "debug"
  Console.group "group"
  Console.log "log in group"
  Console.groupCollapsed "groupCollapsed"
  Console.log "log in groupCollapsed"
  Console.groupEnd
  Console.groupEnd
  Console.grouped "grouped" do 
    Console.log "log in grouped"
