(defconstant +edge-tolerance+ 1d-8)
(defconstant +conflict-cost+ 1000)

(defun validate-candidate (candidate)
  (destructuring-bind (boxes segments) candidate
    (dolist (group (list boxes segments))
      (dolist (quad group)
        (unless (and (listp quad) (= 4 (length quad)) (every #'realp quad))
          (error "Expected four numeric coordinates."))))
    (dolist (box boxes)
      (destructuring-bind (left bottom right top) box
        (unless (and (< left right) (< bottom top))
          (error "Expected a rectangle with positive area."))))))

(defun read-request (input)
  (let ((*read-eval* nil)
        (*read-default-float-format* 'double-float)
        (*readtable* (copy-readtable nil))
        (eof (gensym)))
    (dolist (ch '(#\# #\" #\' #\, #\; #\` #\| #\\))
      (set-macro-character ch (lambda (stream char)
                                (declare (ignore stream char))
                                (error "Unexpected reader syntax."))))
    (destructuring-bind (version kind candidates) (read input)
      (unless (and (eq eof (read input nil eof))
                   (eql version 1)
                   (member kind '(:line :mechanism :flow))
                   (consp candidates))
        (error "Expected one version 1 request with at least one candidate."))
      (mapc #'validate-candidate candidates)
      (values kind candidates))))

(defun off-page-p (quad)
  (destructuring-bind (x1 y1 x2 y2) quad
    (let ((low (- +edge-tolerance+))
          (right (+ 100 +edge-tolerance+))
          (top (+ 70 +edge-tolerance+)))
      (not (and (<= low x1 right) (<= low x2 right)
                (<= low y1 top) (<= low y2 top))))))

(defun overlap-p (a b)
  (destructuring-bind (l1 b1 r1 t1) a
    (destructuring-bind (l2 b2 r2 t2) b
      (and (> (- (min r1 r2) (max l1 l2)) +edge-tolerance+)
           (> (- (min t1 t2) (max b1 b2)) +edge-tolerance+)))))

(defun penetrates-p (box segment)
  "Intersect the parameter intervals where the segment lies inside each axis."
  (destructuring-bind (left bottom right top) box
    (destructuring-bind (x1 y1 x2 y2) segment
      (let ((enter 0) (leave 1))
        (flet ((clip (start end low high)
                 (incf low +edge-tolerance+)
                 (decf high +edge-tolerance+)
                 (cond ((>= low high) nil)
                       ((= start end) (< low start high))
                       (t
                        (let* ((delta (- end start))
                               (a (/ (- low start) delta))
                               (b (/ (- high start) delta)))
                          (setf enter (max enter (min a b))
                                leave (min leave (max a b)))
                          (< enter leave))))))
          (and (clip x1 x2 left right) (clip y1 y2 bottom top)))))))

(defun straddles-p (line segment)
  (destructuring-bind (x y end-x end-y) line
    (let* ((dx (- end-x x))
           (dy (- end-y y))
           (margin (* +edge-tolerance+ (max (abs dx) (abs dy)))))
      (flet ((side (px py) (- (* dx (- py y)) (* dy (- px x)))))
        (destructuring-bind (x1 y1 x2 y2) segment
          (let ((a (side x1 y1)) (b (side x2 y2)))
            (and (< (min a b) (- margin)) (> (max a b) margin))))))))

(defun shared-run-p (a b)
  (destructuring-bind (x y u v) a
    (destructuring-bind (p q r s) b
      (flet ((same (a b) (<= (abs (- a b)) +edge-tolerance+))
             (overlap (a b c d)
               (> (- (min (max a b) (max c d)) (max (min a b) (min c d)))
                  +edge-tolerance+)))
        (or (and (same x u) (same x p) (same x r) (overlap y v q s))
            (and (same y v) (same y q) (same y s) (overlap x u p r)))))))

(defun wire-conflict-p (a b)
  (or (and (straddles-p a b) (straddles-p b a)) (shared-run-p a b)))

(defun count-pairs (predicate items)
  (loop for (item . rest) on items
        sum (count-if (lambda (other) (funcall predicate item other)) rest)))

(defun segment-length (segment)
  (destructuring-bind (x1 y1 x2 y2) segment
    (sqrt (+ (expt (float (- x2 x1) 1d0) 2)
             (expt (float (- y2 y1) 1d0) 2)))))

(defun score-candidate (kind candidate)
  "Rank by conflicts first. A shorter flow route can only break a tie."
  (destructuring-bind (boxes segments) candidate
    (let* ((flow (eq kind :flow))
           (conflicts (+ (count-if #'off-page-p boxes)
                         (count-if #'off-page-p segments)
                         (count-pairs #'overlap-p boxes)
                         (loop for box in boxes
                               sum (count-if (lambda (s) (penetrates-p box s)) segments))
                         (if flow (count-pairs #'wire-conflict-p segments) 0)))
           (length-cost (if flow
                            (min (1- +conflict-cost+)
                                 (floor (loop for s in segments sum (segment-length s))))
                            0)))
      (values (+ (* +conflict-cost+ conflicts) length-cost) conflicts))))

(defun run-policy (input output)
  (multiple-value-bind (kind candidates)
      (handler-case (read-request input)
        (end-of-file () (error "Incomplete AtmaPlot request.")))
    (let ((scores nil) (conflicts nil))
      (dolist (candidate candidates)
        (multiple-value-bind (score count) (score-candidate kind candidate)
          (push score scores)
          (push count conflicts)))
      (setf scores (nreverse scores))
      (format output "{\"choice\":~D,\"scores\":[~{~D~^,~}],\"conflicts\":[~{~D~^,~}]}~%"
              (position (reduce #'min scores) scores) scores (nreverse conflicts)))))

#-atmaplot-test
(run-policy *standard-input* *standard-output*)
