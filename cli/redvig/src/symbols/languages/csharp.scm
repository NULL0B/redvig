; C#. What the captures mean is in specs/cli/symbols.md, § A language.
; Of two patterns that name the same node, the first one counts.

; A file can have several, and then each says it for what is in it.
(namespace_declaration name: (_) @package @owner @skip) @def
(file_scoped_namespace_declaration name: (_) @package @skip)

; `using A.B;` opens a namespace, and `using static A.B.C;` a type. An alias is one name.
(using_directive "static" @static)
(using_directive !name [(qualified_name name: [(identifier) @import.member (generic_name (identifier) @import.member)]) (identifier) @import.member] @path ";" @wildcard) @parts
(using_directive name: (identifier) @import.member)
(using_directive name: (identifier) (qualified_name name: (identifier) @import.member) @path)
(using_directive name: (identifier) @bind.name (qualified_name) @bind.path) @bind

(class_declaration name: (identifier) @name.class body: (_)? @body) @def
(struct_declaration name: (identifier) @name.struct body: (_)? @body) @def
(union_declaration name: (identifier) @name.union body: (_)? @body) @def
(record_declaration name: (identifier) @name.record body: (_)? @body) @def
(record_declaration (parameter_list (parameter name: (identifier) @name.field) @def))
(interface_declaration name: (identifier) @name.interface body: (_)? @body) @def
(enum_declaration name: (identifier) @name.enum body: (_)? @body) @def
(enum_member_declaration name: (identifier) @name.constant) @def
(delegate_declaration name: (identifier) @name.type) @def @scope
(method_declaration name: (identifier) @name.method) @def @scope
(local_function_statement name: (identifier) @name.function) @def @scope
(constructor_declaration name: (identifier) @name.constructor) @def @scope
(property_declaration name: (identifier) @name.field) @def
(event_declaration name: (identifier) @name.field) @def
(event_field_declaration (variable_declaration (variable_declarator name: (identifier) @name.field))) @def
(field_declaration (variable_declaration (variable_declarator name: (identifier) @name.field))) @def
; These have no name of their own.
(destructor_declaration name: (identifier) @other.member) @scope
[(indexer_declaration) (operator_declaration) (conversion_operator_declaration)] @scope

(method_declaration body: (_) @body)
(local_function_statement body: (_) @body)
(constructor_declaration (constructor_initializer) @body)
(constructor_declaration body: (_) @body)
(property_declaration accessors: (_) @body)
(property_declaration value: (arrow_expression_clause) @body)
(event_declaration accessors: (_) @body)
(attribute_list) @annotation
; Not that of an accessor: `Size { get; private set; }` is public.
([
  (class_declaration (modifier) @private)
  (struct_declaration (modifier) @private)
  (union_declaration (modifier) @private)
  (record_declaration (modifier) @private)
  (interface_declaration (modifier) @private)
  (enum_declaration (modifier) @private)
  (delegate_declaration (modifier) @private)
  (method_declaration (modifier) @private)
  (constructor_declaration (modifier) @private)
  (property_declaration (modifier) @private)
  (event_declaration (modifier) @private)
  (event_field_declaration (modifier) @private)
  (field_declaration (modifier) @private)
] (#eq? @private "private"))

; A variable of a condition counts after its `if`, too: `if (x is not Shop shop) return;`
[
  (block)
  (for_statement)
  (foreach_statement)
  (while_statement)
  (using_statement)
  (fixed_statement)
  (switch_section)
  (switch_expression_arm)
  (catch_clause)
  (lambda_expression)
  (anonymous_method_expression)
  (accessor_declaration)
  (arrow_expression_clause)
  (query_expression)
] @scope
(foreach_statement right: (_) @outside)

; All methods of a class can use its parameters, but `Size` of the class above can have the same name: so no use is
; taken for the parameter.
(class_declaration (parameter_list (parameter name: (identifier) @ignore)))
(struct_declaration (parameter_list (parameter name: (identifier) @ignore)))
(parameter name: (identifier) @local)
(parameter_list name: (identifier) @local)
(bracketed_parameter_list name: (identifier) @local)
(receiver_parameter name: (identifier) @ignore)
(implicit_parameter) @local
(variable_declarator name: (identifier) @local)
(foreach_statement type: (_) left: (identifier) @local)
(catch_declaration name: (identifier) @local)
(declaration_expression name: (identifier) @local)
(declaration_pattern name: (identifier) @local)
(recursive_pattern name: (identifier) @local)
(var_pattern name: (identifier) @local)
(list_pattern name: (identifier) @local)
(parenthesized_variable_designation name: (identifier) @local)
(from_clause name: (identifier) @local)
(let_clause name: (identifier) @local)
(join_clause name: (identifier) @local)
(join_into_clause name: (identifier) @local)
(query_expression name: (identifier) @local)
(type_parameter name: (identifier) @ignore)

(base_list [
  (identifier) @inherit.member
  (generic_name (identifier) @inherit.member)
  (qualified_name name: (identifier) @inherit.member)
  (qualified_name name: (generic_name (identifier) @inherit.member))
  (alias_qualified_name name: (identifier) @inherit.member)
  (alias_qualified_name name: (generic_name (identifier) @inherit.member))
  (primary_constructor_base_type type: [
    (identifier) @inherit.member
    (generic_name (identifier) @inherit.member)
    (qualified_name name: (identifier) @inherit.member)
    (qualified_name name: (generic_name (identifier) @inherit.member))
  ])
])

((invocation_expression function: (identifier) @ignore) (#eq? @ignore "nameof"))
; A variable can be called, and then hides the method.
(invocation_expression function: [(identifier) @call (generic_name (identifier) @call.member)])
(invocation_expression function: [
  (member_access_expression name: [(identifier) @call.member (generic_name (identifier) @call.member)])
  (member_binding_expression name: [(identifier) @call.member (generic_name (identifier) @call.member)])
])
(object_creation_expression type: [
  (identifier) @call.member
  (generic_name (identifier) @call.member)
  (qualified_name name: [(identifier) @call.member (generic_name (identifier) @call.member)])
  (alias_qualified_name name: [(identifier) @call.member (generic_name (identifier) @call.member)])
])

(attribute name: [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(explicit_interface_specifier [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(_ type: [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
  (alias_qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(_ returns: [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
  (alias_qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(type_argument_list [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(union_case_list [
  (identifier) @type.member
  (generic_name (identifier) @type.member)
  (qualified_name name: [(identifier) @type.member (generic_name (identifier) @type.member)])
])
(as_expression right: [(identifier) @type.member (generic_name (identifier) @type.member)])
(is_expression right: [(identifier) @type.member (generic_name (identifier) @type.member)])
(type_parameter_constraints_clause (identifier) @type.member)
(qualified_name [(identifier) @other.member (generic_name (identifier) @other.member)])
(alias_qualified_name [(identifier) @other.member (generic_name (identifier) @other.member)])

(member_access_expression name: [(identifier) @other.member (generic_name (identifier) @other.member)])
(member_binding_expression name: [(identifier) @other.member (generic_name (identifier) @other.member)])
; `new Shop { Size = size }`, `shop with { Size = 1 }`, `new { Size = 1 }`, `{ Size: > 1 }`, `f(size: 1)`
(initializer_expression (assignment_expression left: (identifier) @other.member))
(with_initializer . (identifier) @other.member . "=")
(anonymous_object_creation_expression (identifier) @other.member . "=")
; `new { size }` reads the variable, and names a property.
(subpattern . (identifier) @other.member . ":")
(argument name: (identifier) @other.member)
(attribute_argument name: (identifier) @other.member)
(tuple_element name: (identifier) @other.member)
; `#if DEBUG`
(preproc_if (identifier) @other.member)
; The parser reads the first branch of an `#if` only. Most of the others are read too, see branches.rs.
(preproc_else) @words

(labeled_statement . (identifier) @ignore)
(goto_statement "case" (identifier) @other)
(goto_statement (identifier) @ignore)
(break_statement label: (identifier) @ignore)
(continue_statement label: (identifier) @ignore)
(ERROR) @doubt
; It drops words there.
(ERROR) @words
(identifier) @other
